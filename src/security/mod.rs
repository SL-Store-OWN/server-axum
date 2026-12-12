//! Security module

pub mod encryption;
pub mod rate_limiter;
pub mod path_traversal;
pub mod input_validation;
pub mod audit;
pub mod state;

pub use state::SecurityState;
pub use encryption::{encrypt_sensitive, decrypt_sensitive, EncryptedData};
pub use rate_limiter::{RateLimiter, RateLimiterState};
pub use path_traversal::{validate_path, validate_filename, generate_safe_filename};
pub use input_validation::{
    sanitize_html, sanitize_sql, validate_email, validate_url,
    sanitize_filename, validate_pagination, validate_price_cents,
    validate_quantity, validate_uuid, generate_csp_nonce,
};
pub use audit::{AuditLogger, AuditQueryHelper};