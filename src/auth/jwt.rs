//! JWT token management

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};
use uuid::Uuid;
use anyhow::Result;
use std::fs;
use std::path::Path;

/// JWT claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,           // User ID
    pub email: String,
    pub role: String,
    pub iat: i64,              // Issued at
    pub exp: i64,              // Expires at
    pub token_type: String,    // "access" or "refresh"
    pub jti: String,           // JWT ID for revocation
}

/// Token pair (access + refresh)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub access_expires_at: DateTime<Utc>,
    pub refresh_expires_at: DateTime<Utc>,
}

/// JWT manager for token operations
pub struct JwtManager {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    access_ttl: Duration,
    refresh_ttl: Duration,
    issuer: String,
}

impl JwtManager {
    /// Create new JWT manager from settings
    pub fn new(
        private_key_path: &Path,
        public_key_path: &Path,
        access_ttl: Duration,
        refresh_ttl: Duration,
        issuer: String,
    ) -> Result<Self> {
        let private_key = fs::read(private_key_path)?;
        let public_key = fs::read(public_key_path)?;

        let encoding_key = EncodingKey::from_rsa_pem(&private_key)?;
        let decoding_key = DecodingKey::from_rsa_pem(&public_key)?;

        Ok(Self {
            encoding_key,
            decoding_key,
            access_ttl,
            refresh_ttl,
            issuer,
        })
    }

    /// Generate token pair for user
    pub fn generate_tokens(
        &self,
        user_id: Uuid,
        email: &str,
        role: &str,
    ) -> Result<TokenPair> {
        let now = Utc::now();
        let access_expires_at = now + self.access_ttl;
        let refresh_expires_at = now + self.refresh_ttl;

        let access_jti = Uuid::new_v4().to_string();
        let refresh_jti = Uuid::new_v4().to_string();

        let access_claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            role: role.to_string(),
            iat: now.timestamp(),
            exp: access_expires_at.timestamp(),
            token_type: "access".to_string(),
            jti: access_jti,
        };

        let refresh_claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            role: role.to_string(),
            iat: now.timestamp(),
            exp: refresh_expires_at.timestamp(),
            token_type: "refresh".to_string(),
            jti: refresh_jti,
        };

        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.issuer.clone());

        let access_token = encode(&header, &access_claims, &self.encoding_key)?;
        let refresh_token = encode(&header, &refresh_claims, &self.encoding_key)?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            access_expires_at,
            refresh_expires_at,
        })
    }

    /// Validate and decode access token
    pub fn validate_access_token(&self, token: &str) -> Result<Claims> {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[&self.issuer]);
        validation.validate_exp = true;

        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)?;

        if token_data.claims.token_type != "access" {
            return Err(anyhow::anyhow!("Invalid token type"));
        }

        Ok(token_data.claims)
    }

    /// Validate and decode refresh token
    pub fn validate_refresh_token(&self, token: &str) -> Result<Claims> {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[&self.issuer]);
        validation.validate_exp = true;

        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)?;

        if token_data.claims.token_type != "refresh" {
            return Err(anyhow::anyhow!("Invalid token type"));
        }

        Ok(token_data.claims)
    }

    /// Get token expiration from claims
    pub fn get_expiration(&self, claims: &Claims) -> DateTime<Utc> {
        DateTime::from_timestamp(claims.exp, 0).unwrap_or_else(Utc::now)
    }
}