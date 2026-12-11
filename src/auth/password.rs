//! Password hashing and verification using Argon2id

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use anyhow::Result;

/// Hash a password using Argon2id
pub fn hash_password(password: &str, memory: u32, iterations: u32, parallelism: u32) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);

    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon2::Params::new(memory, iterations, parallelism, None)?,
    );

    let password_hash = argon2.hash_password(password.as_bytes(), &salt)?
        .to_string();

    Ok(password_hash)
}

/// Verify a password against its hash
pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    let parsed_hash = PasswordHash::new(hash)?;
    let argon2 = Argon2::default();

    Ok(argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
}

/// Validate password strength
pub fn validate_password_strength(password: &str) -> Result<()> {
    if password.len() < 12 {
        return Err(anyhow::anyhow!("Password must be at least 12 characters"));
    }

    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password.chars().any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c));

    if !has_upper {
        return Err(anyhow::anyhow!("Password must contain at least one uppercase letter"));
    }
    if !has_lower {
        return Err(anyhow::anyhow!("Password must contain at least one lowercase letter"));
    }
    if !has_digit {
        return Err(anyhow::anyhow!("Password must contain at least one digit"));
    }
    if !has_special {
        return Err(anyhow::anyhow!("Password must contain at least one special character"));
    }

    Ok(())
}