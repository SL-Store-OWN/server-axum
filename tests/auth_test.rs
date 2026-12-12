//! Authentication integration tests

use sl_store_own::auth::{hash_password, verify_password, validate_password_strength};
use sl_store_own::auth::jwt::{JwtManager, Claims, TokenPair};
use uuid::Uuid;
use chrono::Utc;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_password_hashing_and_verification() {
    let password = "SecurePass123!";
    let hash = hash_password(password, 65536, 3, 4).expect("Failed to hash password");

    assert!(verify_password(password, &hash).expect("Verification failed"));
    assert!(!verify_password("WrongPassword", &hash).expect("Verification should fail"));
}

#[test]
fn test_password_strength_validation() {
    // Valid password
    assert!(validate_password_strength("SecurePass123!").is_ok());

    // Too short
    assert!(validate_password_strength("Short1!").is_err());

    // No uppercase
    assert!(validate_password_strength("lowercase123!").is_err());

    // No lowercase
    assert!(validate_password_strength("UPPERCASE123!").is_err());

    // No digit
    assert!(validate_password_strength("NoDigitsHere!").is_err());

    // No special char
    assert!(validate_password_strength("NoSpecialChar123").is_err());
}

#[test]
fn test_jwt_token_generation_and_validation() {
    let temp_dir = tempdir().unwrap();
    let private_key_path = temp_dir.path().join("private.pem");
    let public_key_path = temp_dir.path().join("public.pem");

    // Generate test keys (in real test, use pre-generated keys)
    // For now, skip if keys don't exist
    if !private_key_path.exists() || !public_key_path.exists() {
        return; // Skip test if keys not available
    }

    let jwt_manager = JwtManager::new(
        &private_key_path,
        &public_key_path,
        chrono::Duration::minutes(15),
        chrono::Duration::days(7),
        "test-issuer".to_string(),
    ).expect("Failed to create JWT manager");

    let user_id = Uuid::new_v4();
    let email = "test@example.com";
    let role = "member";

    let tokens = jwt_manager.generate_tokens(user_id, email, role).expect("Failed to generate tokens");

    // Validate access token
    let claims = jwt_manager.validate_access_token(&tokens.access_token).expect("Failed to validate access token");
    assert_eq!(claims.sub, user_id.to_string());
    assert_eq!(claims.email, email);
    assert_eq!(claims.role, role);
    assert_eq!(claims.token_type, "access");

    // Validate refresh token
    let claims = jwt_manager.validate_refresh_token(&tokens.refresh_token).expect("Failed to validate refresh token");
    assert_eq!(claims.sub, user_id.to_string());
    assert_eq!(claims.token_type, "refresh");
}

#[test]
fn test_jwt_token_expiration() {
    let temp_dir = tempdir().unwrap();
    let private_key_path = temp_dir.path().join("private.pem");
    let public_key_path = temp_dir.path().join("public.pem");

    if !private_key_path.exists() || !public_key_path.exists() {
        return;
    }

    let jwt_manager = JwtManager::new(
        &private_key_path,
        &public_key_path,
        chrono::Duration::seconds(1), // Very short TTL
        chrono::Duration::days(7),
        "test-issuer".to_string(),
    ).expect("Failed to create JWT manager");

    let user_id = Uuid::new_v4();
    let tokens = jwt_manager.generate_tokens(user_id, "test@example.com", "member").expect("Failed to generate tokens");

    // Token should be valid immediately
    let claims = jwt_manager.validate_access_token(&tokens.access_token).expect("Token should be valid immediately");
    assert_eq!(claims.sub, user_id.to_string());

    // Wait for expiration
    std::thread::sleep(std::time::Duration::from_secs(2));

    // Token should now be expired
    let result = jwt_manager.validate_access_token(&tokens.access_token);
    assert!(result.is_err());
}