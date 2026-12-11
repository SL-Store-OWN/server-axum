//! Post-Quantum Cryptography (PQC) module
//!
//! Implements ML-KEM-768 (Kyber) for key encapsulation and
//! ML-DSA-65 (Dilithium) for digital signatures.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use pqcrypto::kem::kyber768::{self, PublicKey as KemPublicKey, SecretKey as KemSecretKey, Ciphertext, SharedSecret};
use pqcrypto::sign::dilithium5::{self, PublicKey as SigPublicKey, SecretKey as SigSecretKey, DetachedSignature};
use pqcrypto::traits::{kem::PublicKey as KemPublicKeyTrait, kem::SecretKey as KemSecretKeyTrait, kem::Ciphertext as CiphertextTrait, kem::SharedSecret as SharedSecretTrait, sign::PublicKey as SigPublicKeyTrait, sign::SecretKey as SigSecretKeyTrait, sign::DetachedSignature as DetachedSignatureTrait};
use rand::rngs::OsRng;
use zeroize::Zeroize;
use tracing::{info, warn};

/// PQC key pair for KEM (Key Encapsulation Mechanism)
#[derive(Clone)]
pub struct KemKeyPair {
    pub public_key: KemPublicKey,
    pub secret_key: KemSecretKey,
}

impl Zeroize for KemKeyPair {
    fn zeroize(&mut self) {
        self.secret_key.as_bytes_mut().zeroize();
    }
}

impl Drop for KemKeyPair {
    fn drop(&mut self) {
        self.zeroize();
    }
}

/// PQC key pair for Signatures
#[derive(Clone)]
pub struct SigKeyPair {
    pub public_key: SigPublicKey,
    pub secret_key: SigSecretKey,
}

impl Zeroize for SigKeyPair {
    fn zeroize(&mut self) {
        self.secret_key.as_bytes_mut().zeroize();
    }
}

impl Drop for SigKeyPair {
    fn drop(&mut self) {
        self.zeroize();
    }
}

/// Combined PQC keys
pub struct PqcKeys {
    pub kem: KemKeyPair,
    pub sig: SigKeyPair,
}

/// PQC Manager for encryption/decryption and signing/verification
pub struct PqcManager {
    keys: Arc<PqcKeys>,
}

impl PqcManager {
    /// Generate new PQC key pair
    pub fn generate() -> Result<PqcKeys> {
        let (kem_pk, kem_sk) = kyber768::keypair();
        let (sig_pk, sig_sk) = dilithium5::keypair();

        Ok(PqcKeys {
            kem: KemKeyPair {
                public_key: kem_pk,
                secret_key: kem_sk,
            },
            sig: SigKeyPair {
                public_key: sig_pk,
                secret_key: sig_sk,
            },
        })
    }

    /// Load keys from disk
    pub fn load_from_dir(key_dir: &Path) -> Result<Self> {
        let kem_pk_bytes = fs::read(key_dir.join("kem_public.key"))?;
        let kem_sk_bytes = fs::read(key_dir.join("kem_secret.key"))?;
        let sig_pk_bytes = fs::read(key_dir.join("sig_public.key"))?;
        let sig_sk_bytes = fs::read(key_dir.join("sig_secret.key"))?;

        let kem_pk = KemPublicKey::from_bytes(&kem_pk_bytes)
            .context("Failed to parse KEM public key")?;
        let kem_sk = KemSecretKey::from_bytes(&kem_sk_bytes)
            .context("Failed to parse KEM secret key")?;
        let sig_pk = SigPublicKey::from_bytes(&sig_pk_bytes)
            .context("Failed to parse SIG public key")?;
        let sig_sk = SigSecretKey::from_bytes(&sig_sk_bytes)
            .context("Failed to parse SIG secret key")?;

        Ok(Self {
            keys: Arc::new(PqcKeys {
                kem: KemKeyPair { public_key: kem_pk, secret_key: kem_sk },
                sig: SigKeyPair { public_key: sig_pk, secret_key: sig_sk },
            }),
        })
    }

    /// Save keys to disk
    pub fn save_to_dir(&self, key_dir: &Path) -> Result<()> {
        fs::create_dir_all(key_dir)?;

        fs::write(key_dir.join("kem_public.key"), self.keys.kem.public_key.as_bytes())?;
        fs::write(key_dir.join("kem_secret.key"), self.keys.kem.secret_key.as_bytes())?;
        fs::write(key_dir.join("sig_public.key"), self.keys.sig.public_key.as_bytes())?;
        fs::write(key_dir.join("sig_secret.key"), self.keys.sig.secret_key.as_bytes())?;

        // Set restrictive permissions (Unix only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(key_dir.join("kem_secret.key"))?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(key_dir.join("kem_secret.key"), perms)?;
            fs::set_permissions(key_dir.join("sig_secret.key"), perms)?;
        }

        Ok(())
    }

    /// Create new manager with generated or loaded keys
    pub fn new(key_dir: &Path) -> Result<Self> {
        if key_dir.join("kem_public.key").exists() {
            info!("Loading existing PQC keys from {}", key_dir.display());
            Self::load_from_dir(key_dir)
        } else {
            info!("Generating new PQC keys in {}", key_dir.display());
            let keys = Self::generate()?;
            let manager = Self { keys: Arc::new(keys) };
            manager.save_to_dir(key_dir)?;
            Ok(manager)
        }
    }

    /// Get KEM public key bytes
    pub fn kem_public_key(&self) -> Vec<u8> {
        self.keys.kem.public_key.as_bytes().to_vec()
    }

    /// Get SIG public key bytes
    pub fn sig_public_key(&self) -> Vec<u8> {
        self.keys.sig.public_key.as_bytes().to_vec()
    }

    /// Encapsulate a shared secret for the given public key
    pub fn encapsulate(&self, public_key: &KemPublicKey) -> Result<(SharedSecret, Ciphertext)> {
        let (shared_secret, ciphertext) = kyber768::encapsulate(public_key);
        Ok((shared_secret, ciphertext))
    }

    /// Decapsulate a shared secret using our secret key
    pub fn decapsulate(&self, ciphertext: &Ciphertext) -> Result<SharedSecret> {
        let shared_secret = kyber768::decapsulate(ciphertext, &self.keys.kem.secret_key);
        Ok(shared_secret)
    }

    /// Sign a message
    pub fn sign(&self, message: &[u8]) -> Result<DetachedSignature> {
        let signature = dilithium5::detached_sign(message, &self.keys.sig.secret_key);
        Ok(signature)
    }

    /// Verify a signature
    pub fn verify(&self, public_key: &SigPublicKey, message: &[u8], signature: &DetachedSignature) -> Result<bool> {
        Ok(dilithium5::verify_detached_signature(signature, message, public_key).is_ok())
    }

    /// Hybrid encryption: X25519 + ML-KEM-768
    /// Returns (ciphertext, encapsulated_key, ephemeral_public_key)
    pub fn hybrid_encrypt(&self, recipient_kem_pk: &KemPublicKey, recipient_x25519_pk: &[u8; 32], plaintext: &[u8]) -> Result<(Vec<u8>, Ciphertext, [u8; 32])> {
        use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519StaticSecret};
        use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
        use rand::RngCore;

        // Generate ephemeral X25519 key pair
        let ephemeral_sk = X25519StaticSecret::random_from_rng(OsRng);
        let ephemeral_pk = X25519PublicKey::from(&ephemeral_sk);

        // Perform X25519 key exchange
        let recipient_pk = X25519PublicKey::from(*recipient_x25519_pk);
        let x25519_shared = ephemeral_sk.diffie_hellman(&recipient_pk);

        // Perform ML-KEM-768 encapsulation
        let (kem_shared, kem_ciphertext) = self.encapsulate(recipient_kem_pk)?;

        // Combine shared secrets: HKDF(x25519_shared || kem_shared)
        let mut combined = Vec::new();
        combined.extend_from_slice(x25519_shared.as_bytes());
        combined.extend_from_slice(kem_shared.as_bytes());

        use hkdf::Hkdf;
        use sha2::Sha256;
        let hk = Hkdf::<Sha256>::new(None, &combined);
        let mut aes_key = [0u8; 32];
        hk.expand(b"sl-store-own-hybrid", &mut aes_key)?;

        // Encrypt with AES-256-GCM
        let cipher = Aes256Gcm::new_from_slice(&aes_key)?;
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let mut ciphertext = cipher.encrypt(nonce, plaintext)
            .map_err(|e| anyhow::anyhow!("AES-GCM encryption failed: {}", e))?;

        // Prepend nonce to ciphertext
        let mut full_ciphertext = Vec::with_capacity(12 + ciphertext.len());
        full_ciphertext.extend_from_slice(&nonce_bytes);
        full_ciphertext.append(&mut ciphertext);

        Ok((full_ciphertext, kem_ciphertext, ephemeral_pk.to_bytes()))
    }

    /// Hybrid decryption
    pub fn hybrid_decrypt(&self, our_x25519_sk: &[u8; 32], ciphertext: &[u8], kem_ciphertext: &Ciphertext, sender_ephemeral_pk: &[u8; 32]) -> Result<Vec<u8>> {
        use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519StaticSecret};
        use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
        use hkdf::Hkdf;
        use sha2::Sha256;

        if ciphertext.len() < 12 {
            return Err(anyhow::anyhow!("Ciphertext too short"));
        }

        // Extract nonce and actual ciphertext
        let nonce_bytes: [u8; 12] = ciphertext[..12].try_into()?;
        let actual_ciphertext = &ciphertext[12..];

        // Perform X25519 key exchange
        let our_sk = X25519StaticSecret::from(*our_x25519_sk);
        let sender_pk = X25519PublicKey::from(*sender_ephemeral_pk);
        let x25519_shared = our_sk.diffie_hellman(&sender_pk);

        // Perform ML-KEM-768 decapsulation
        let kem_shared = self.decapsulate(kem_ciphertext)?;

        // Combine shared secrets
        let mut combined = Vec::new();
        combined.extend_from_slice(x25519_shared.as_bytes());
        combined.extend_from_slice(kem_shared.as_bytes());

        // Derive AES key
        let hk = Hkdf::<Sha256>::new(None, &combined);
        let mut aes_key = [0u8; 32];
        hk.expand(b"sl-store-own-hybrid", &mut aes_key)?;

        // Decrypt with AES-256-GCM
        let cipher = Aes256Gcm::new_from_slice(&aes_key)?;
        let nonce = Nonce::from_slice(&nonce_bytes);

        let plaintext = cipher.decrypt(nonce, actual_ciphertext)
            .map_err(|e| anyhow::anyhow!("AES-GCM decryption failed: {}", e))?;

        Ok(plaintext)
    }

    /// Encrypt data for storage (using our own public key)
    pub fn encrypt_for_storage(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let (shared_secret, ciphertext) = self.encapsulate(&self.keys.kem.public_key)?;

        // Use shared secret as AES key
        use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
        use hkdf::Hkdf;
        use sha2::Sha256;
        use rand::RngCore;

        let hk = Hkdf::<Sha256>::new(None, shared_secret.as_bytes());
        let mut aes_key = [0u8; 32];
        hk.expand(b"sl-store-own-storage", &mut aes_key)?;

        let cipher = Aes256Gcm::new_from_slice(&aes_key)?;
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let mut encrypted = cipher.encrypt(nonce, plaintext)
            .map_err(|e| anyhow::anyhow!("AES-GCM encryption failed: {}", e))?;

        // Format: [kem_ciphertext_len:2][kem_ciphertext][nonce:12][encrypted_data]
        let kem_ct_bytes = ciphertext.as_bytes();
        let mut result = Vec::with_capacity(2 + kem_ct_bytes.len() + 12 + encrypted.len());
        result.extend_from_slice(&(kem_ct_bytes.len() as u16).to_le_bytes());
        result.extend_from_slice(kem_ct_bytes);
        result.extend_from_slice(&nonce_bytes);
        result.append(&mut encrypted);

        Ok(result)
    }

    /// Decrypt data from storage
    pub fn decrypt_from_storage(&self, data: &[u8]) -> Result<Vec<u8>> {
        use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
        use hkdf::Hkdf;
        use sha2::Sha256;

        if data.len() < 2 + 12 {
            return Err(anyhow::anyhow!("Data too short"));
        }

        // Parse format
        let kem_ct_len = u16::from_le_bytes([data[0], data[1]]) as usize;
        if data.len() < 2 + kem_ct_len + 12 {
            return Err(anyhow::anyhow!("Data truncated"));
        }

        let kem_ct_bytes = &data[2..2 + kem_ct_len];
        let nonce_bytes = &data[2 + kem_ct_len..2 + kem_ct_len + 12];
        let encrypted = &data[2 + kem_ct_len + 12..];

        // Decapsulate
        let kem_ciphertext = Ciphertext::from_bytes(kem_ct_bytes)
            .context("Failed to parse KEM ciphertext")?;
        let shared_secret = self.decapsulate(&kem_ciphertext)?;

        // Derive AES key
        let hk = Hkdf::<Sha256>::new(None, shared_secret.as_bytes());
        let mut aes_key = [0u8; 32];
        hk.expand(b"sl-store-own-storage", &mut aes_key)?;

        // Decrypt
        let cipher = Aes256Gcm::new_from_slice(&aes_key)?;
        let nonce = Nonce::from_slice(nonce_bytes);

        let plaintext = cipher.decrypt(nonce, encrypted)
            .map_err(|e| anyhow::anyhow!("AES-GCM decryption failed: {}", e))?;

        Ok(plaintext)
    }
}

/// Generate X25519 key pair for hybrid encryption
pub fn generate_x25519_keypair() -> ([u8; 32], [u8; 32]) {
    use x25519_dalek::{PublicKey, StaticSecret};
    use rand::rngs::OsRng;

    let secret = StaticSecret::random_from_rng(OsRng);
    let public = PublicKey::from(&secret);
    (secret.to_bytes(), public.to_bytes())
}