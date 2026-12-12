//! Authentication module

pub mod jwt;
pub mod password;
pub mod middleware;
pub mod rate_limit;
pub mod state;
pub mod email;

pub use state::AuthState;
pub use jwt::{JwtManager, Claims, TokenPair};
pub use password::{hash_password, verify_password};
pub use middleware::{auth_middleware, optional_auth_middleware, require_role, require_any_role};
pub use rate_limit::{login_rate_limit, LoginRateLimiter};
pub use email::{EmailService, generate_verification_token, verify_email_token, generate_password_reset_token, verify_password_reset_token};