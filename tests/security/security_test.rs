//! Security integration tests

use sl_store_own::security::{
    path_traversal::{validate_path, validate_filename, generate_safe_filename},
    input_validation::{
        sanitize_html, sanitize_sql, validate_email, validate_url,
        validate_pagination, validate_price_cents, validate_quantity,
        validate_uuid, generate_csp_nonce,
    },
    rate_limiter::RateLimiter,
};
use std::path::Path;
use uuid::Uuid;

#[test]
fn test_path_traversal_prevention() {
    let base_dir = Path::new("/safe/base");

    // Valid paths
    assert!(validate_path(base_dir, "file.txt").is_ok());
    assert!(validate_path(base_dir, "subdir/file.txt").is_ok());
    assert!(validate_path(base_dir, "subdir/nested/file.txt").is_ok());

    // Path traversal attempts
    assert!(validate_path(base_dir, "../etc/passwd").is_err());
    assert!(validate_path(base_dir, "subdir/../../etc/passwd").is_err());
    assert!(validate_path(base_dir, "..").is_err());
    assert!(validate_path(base_dir, "../").is_err());
    assert!(validate_path(base_dir, "subdir/..").is_err());

    // Absolute paths
    assert!(validate_path(base_dir, "/etc/passwd").is_err());
    assert!(validate_path(base_dir, "C:\\Windows\\System32").is_err());
}

#[test]
fn test_filename_validation() {
    // Valid filenames
    assert!(validate_filename("file.txt").is_ok());
    assert!(validate_filename("document.pdf").is_ok());
    assert!(validate_filename("image_123.png").is_ok());
    assert!(validate_filename("file-name.doc").is_ok());
    assert!(validate_filename("file_name.txt").is_ok());

    // Invalid filenames
    assert!(validate_filename("").is_err());
    assert!(validate_filename("file..txt").is_err());
    assert!(validate_filename("file/name.txt").is_err());
    assert!(validate_filename("file\\name.txt").is_err());
    assert!(validate_filename("CON").is_err());
    assert!(validate_filename("PRN").is_err());
    assert!(validate_filename("AUX").is_err());
    assert!(validate_filename("NUL").is_err());
    assert!(validate_filename("COM1").is_err());
    assert!(validate_filename("LPT1").is_err());

    // Control characters
    assert!(validate_filename("file\x00.txt").is_err());
    assert!(validate_filename("file\x1F.txt").is_err());

    // Too long
    let long_name = "a".repeat(256);
    assert!(validate_filename(&long_name).is_err());
}

#[test]
fn test_safe_filename_generation() {
    let safe = generate_safe_filename("document.pdf");
    assert!(safe.ends_with(".pdf"));
    assert!(safe.len() > 4); // UUID + extension

    let safe2 = generate_safe_filename("script.js");
    assert!(safe2.ends_with(".js"));

    let safe3 = generate_safe_filename("noextension");
    assert!(!safe3.contains("."));
}

#[test]
fn test_html_sanitization() {
    // Basic HTML escaping
    assert_eq!(sanitize_html("<script>alert('xss')</script>"), "&lt;script&gt;alert(&#x27;xss&#x27;)&lt;/script&gt;");
    assert_eq!(sanitize_html("<img src=x onerror=alert(1)>"), "&lt;img src=x onerror=alert(1)&gt;");
    assert_eq!(sanitize_html("Normal text"), "Normal text");
    assert_eq!(sanitize_html("A & B"), "A &amp; B");
    assert_eq!(sanitize_html("\"Quoted\""), "&quot;Quoted&quot;");
    assert_eq!(sanitize_html("'Single'"), "&#x27;Single&#x27;");
}

#[test]
fn test_sql_sanitization() {
    assert_eq!(sanitize_sql("O'Reilly"), "O''Reilly");
    assert_eq!(sanitize_sql("test; DROP TABLE users;"), "test DROP TABLE users");
    assert_eq!(sanitize_sql("test -- comment"), "test  comment");
    assert_eq!(sanitize_sql("test /* comment */"), "test  comment ");
}

#[test]
fn test_email_validation() {
    // Valid emails
    assert!(validate_email("user@example.com").is_ok());
    assert!(validate_email("user.name@example.com").is_ok());
    assert!(validate_email("user+tag@example.org").is_ok());
    assert!(validate_email("user123@test-domain.com").is_ok());

    // Invalid emails
    assert!(validate_email("").is_err());
    assert!(validate_email("invalid").is_err());
    assert!(validate_email("@example.com").is_err());
    assert!(validate_email("user@").is_err());
    assert!(validate_email("user@.com").is_err());
    assert!(validate_email("user@domain").is_err());
    assert!(validate_email("user@domain.c").is_err()); // TLD too short

    // Too long
    let long_email = "a".repeat(250) + "@example.com";
    assert!(validate_email(&long_email).is_err());
}

#[test]
fn test_url_validation() {
    // Valid URLs
    assert!(validate_url("https://example.com").is_ok());
    assert!(validate_url("http://example.com").is_ok());
    assert!(validate_url("https://sub.example.com/path").is_ok());
    assert!(validate_url("https://example.com:8080/path?query=value").is_ok());

    // Invalid URLs
    assert!(validate_url("").is_err());
    assert!(validate_url("not-a-url").is_err());
    assert!(validate_url("ftp://example.com").is_err());
    assert!(validate_url("javascript:alert(1)").is_err());
    assert!(validate_url("http://").is_err());
}

#[test]
fn test_pagination_validation() {
    // Valid pagination
    let (limit, cursor) = validate_pagination(Some(10), None).expect("Valid pagination");
    assert_eq!(limit, 10);
    assert!(cursor.is_none());

    let (limit, cursor) = validate_pagination(Some(50), Some("550e8400-e29b-41d4-a716-446655440000")).expect("Valid pagination with cursor");
    assert_eq!(limit, 50);
    assert!(cursor.is_some());

    // Limit clamping
    let (limit, _) = validate_pagination(Some(200), None).expect("Limit should be clamped");
    assert_eq!(limit, 100); // Max 100

    let (limit, _) = validate_pagination(Some(0), None).expect("Limit should be at least 1");
    assert_eq!(limit, 1); // Min 1

    // Invalid cursor
    let result = validate_pagination(Some(10), Some("invalid-uuid"));
    assert!(result.is_err());
}

#[test]
fn test_uuid_validation() {
    let valid_uuid = "550e8400-e29b-41d4-a716-446655440000";
    assert!(validate_uuid(valid_uuid).is_ok());

    assert!(validate_uuid("").is_err());
    assert!(validate_uuid("not-a-uuid").is_err());
    assert!(validate_uuid("123").is_err());
    assert!(validate_uuid("550e8400-e29b-41d4-a716").is_err()); // Too short
}

#[test]
fn test_csp_nonce_generation() {
    let nonce1 = generate_csp_nonce();
    let nonce2 = generate_csp_nonce();

    assert!(!nonce1.is_empty());
    assert_eq!(nonce1.len(), nonce2.len()); // Should be consistent length
    assert_ne!(nonce1, nonce2); // Should be random

    // Should be valid base64 URL-safe
    assert!(base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(&nonce1).is_ok());
}

#[test]
fn test_rate_limiter_token_bucket() {
    let mut limiter = RateLimiter::new();

    // Should allow requests up to limit
    for i in 0..10 {
        let allowed = limiter.check("test-key", 10, 60).expect("Should allow");
        assert!(allowed);
    }

    // Should reject after limit
    let allowed = limiter.check("test-key", 10, 60).expect("Should reject");
    assert!(!allowed);
}

#[test]
fn test_price_cents_validation() {
    assert!(validate_price_cents(0).is_ok());
    assert!(validate_price_cents(100).is_ok());
    assert!(validate_price_cents(999_999_999).is_ok());

    assert!(validate_price_cents(-1).is_err());
    assert!(validate_price_cents(1_000_000_000).is_err());
}

#[test]
fn test_quantity_validation() {
    assert!(validate_quantity(1).is_ok());
    assert!(validate_quantity(100).is_ok());
    assert!(validate_quantity(10000).is_ok());

    assert!(validate_quantity(0).is_err());
    assert!(validate_quantity(-1).is_err());
    assert!(validate_quantity(10001).is_err());
}

#[test]
fn test_csp_nonce_format() {
    let nonce = generate_csp_nonce();
    let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(&nonce).expect("Valid base64");
    assert_eq!(decoded.len(), 32); // 256 bits
}