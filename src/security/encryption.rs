//! Encryption utilities using PQC

use crate::config::PqcManager;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Encrypted data container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedData {
    pub data: Vec<u8>,
    pub algorithm: String,
    pub version: u32,
}

/// Encrypt sensitive data using PQC
pub fn encrypt_sensitive(pqc: &Arc<PqcManager>, plaintext: &[u8]) -> Result<EncryptedData> {
    let encrypted = pqc.encrypt_for_storage(plaintext)?;

    Ok(EncryptedData {
        data: encrypted,
        algorithm: "ML-KEM-768+AES-256-GCM".to_string(),
        version: 1,
    })
}

/// Decrypt sensitive data using PQC
pub fn decrypt_sensitive(pqc: &Arc<PqcManager>, encrypted: &EncryptedData) -> Result<Vec<u8>> {
    if encrypted.version != 1 {
        return Err(anyhow::anyhow!("Unsupported encryption version"));
    }

    pqc.decrypt_from_storage(&encrypted.data)
}

/// Encrypt API key for storage
pub fn encrypt_api_key(pqc: &Arc<PqcManager>, api_key: &str) -> Result<EncryptedData> {
    encrypt_sensitive(pqc, api_key.as_bytes())
}

/// Decrypt API key from storage
pub fn decrypt_api_key(pqc: &Arc<PqcManager>, encrypted: &EncryptedData) -> Result<String> {
    let decrypted = decrypt_sensitive(pqc, encrypted)?;
    String::from_utf8(decrypted).map_err(|e| anyhow::anyhow!("Invalid UTF-8: {}", e))
}

/// Encrypt PII (Personally Identifiable Information)
pub fn encrypt_pii(pqc: &Arc<PqcManager>, pii: &str) -> Result<EncryptedData> {
    encrypt_sensitive(pqc, pii.as_bytes())
}

/// Decrypt PII
pub fn decrypt_pii(pqc: &Arc<PqcManager>, encrypted: &EncryptedData) -> Result<String> {
    let decrypted = decrypt_sensitive(pqc, encrypted)?;
    String::from_utf8(decrypted).map_err(|e| anyhow::anyhow!("Invalid UTF-8: {}", e))
}

/// Encrypt audit log sensitive fields
pub fn encrypt_audit_fields(pqc: &Arc<PqcManager>, fields: &serde_json::Value) -> Result<serde_json::Value> {
    // For now, encrypt the entire JSON as a blob
    let json_bytes = serde_json::to_vec(fields)?;
    let encrypted = encrypt_sensitive(pqc, &json_bytes)?;
    Ok(serde_json::to_value(encrypted)?)
}

/// Decrypt audit log sensitive fields
pub fn decrypt_audit_fields(pqc: &Arc<PqcManager>, encrypted: &serde_json::Value) -> Result<serde_json::Value> {
    let encrypted_data: EncryptedData = serde_json::from_value(encrypted.clone())?;
    let decrypted = decrypt_sensitive(pqc, &encrypted_data)?;
    serde_json::from_slice(&decrypted).map_err(|e| anyhow::anyhow!("Failed to parse decrypted JSON: {}", e))
}