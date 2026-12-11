//! Authentication module

pub mod jwt;
pub mod password;
pub mod middleware;
pub mod rate_limit;
pub mod state;

pub use state::AuthState;
pub use jwt::{JwtManager, Claims, TokenPair};
pub use password::{hash_password, verify_password};
pub use middleware::{auth_middleware, optional_auth_middleware, require_role, require_any_role};
pub use rate_limit::{login_rate_limit, LoginRateLimiter};