//! Email verification and password reset

use crate::config::Settings;
use crate::db::models::User;
use crate::db::repositories::UserRepository;
use anyhow::Result;
use uuid::Uuid;
use chrono::{DateTime, Utc, Duration};
use lettre::{
    message::{header, Mailbox, MultiPart, SinglePart},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use std::sync::Arc;
use tracing::{info, warn};

/// Email service for sending verification and reset emails
pub struct EmailService {
    settings: Arc<Settings>,
    mailer: Option<AsyncSmtpTransport<Tokio1Executor>>,
}

impl EmailService {
    pub fn new(settings: Arc<Settings>) -> Self {
        // SMTP configuration would come from settings
        let mailer = None; // Configure when SMTP settings available

        Self { settings, mailer }
    }

    /// Send email verification
    pub async fn send_verification_email(&self, user: &User, token: &str) -> Result<()> {
        let verify_url = format!("{}/verify-email?token={}", self.settings.app_url, token);

        let html_body = format!(
            r#"
            <!DOCTYPE html>
            <html>
            <body style="font-family: system-ui, sans-serif; max-width: 600px; margin: 0 auto; padding: 20px;">
                <h1 style="color: #1a1a2e;">Welcome to SL-Store-OWN!</h1>
                <p>Hi {},</p>
                <p>Thanks for registering. Please verify your email address by clicking the button below:</p>
                <p style="text-align: center; margin: 30px 0;">
                    <a href="{}" style="background: #6366f1; color: white; padding: 12px 24px; text-decoration: none; border-radius: 8px; display: inline-block;">
                        Verify Email Address
                    </a>
                </p>
                <p>Or copy this link: <a href="{}">{}</a></p>
                <p>This link expires in 24 hours.</p>
                <hr style="margin: 30px 0; border: none; border-top: 1px solid #e0e0e0;">
                <p style="color: #808090; font-size: 12px;">If you didn't create an account, you can safely ignore this email.</p>
            </body>
            </html>
            "#,
            user.display_name, verify_url, verify_url, verify_url
        );

        self.send_email(&user.email, "Verify your SL-Store-OWN account", &html_body).await
    }

    /// Send password reset email
    pub async fn send_password_reset_email(&self, user: &User, token: &str) -> Result<()> {
        let reset_url = format!("{}/reset-password?token={}", self.settings.app_url, token);

        let html_body = format!(
            r#"
            <!DOCTYPE html>
            <html>
            <body style="font-family: system-ui, sans-serif; max-width: 600px; margin: 0 auto; padding: 20px;">
                <h1 style="color: #1a1a2e;">Password Reset Request</h1>
                <p>Hi {},</p>
                <p>You requested a password reset. Click the button below to set a new password:</p>
                <p style="text-align: center; margin: 30px 0;">
                    <a href="{}" style="background: #ef4444; color: white; padding: 12px 24px; text-decoration: none; border-radius: 8px; display: inline-block;">
                        Reset Password
                    </a>
                </p>
                <p>Or copy this link: <a href="{}">{}</a></p>
                <p>This link expires in 1 hour.</p>
                <hr style="margin: 30px 0; border: none; border-top: 1px solid #e0e0e0;">
                <p style="color: #808090; font-size: 12px;">If you didn't request this, please ignore this email and your password will remain unchanged.</p>
            </body>
            </html>
            "#,
            user.display_name, reset_url, reset_url, reset_url
        );

        self.send_email(&user.email, "Reset your SL-Store-OWN password", &html_body).await
    }

    /// Send email using configured mailer
    async fn send_email(&self, to: &str, subject: &str, html_body: &str) -> Result<()> {
        if let Some(mailer) = &self.mailer {
            let from_mailbox: Mailbox = self.settings.smtp_from.parse()?;
            let to_mailbox: Mailbox = to.parse()?;

            let email = Message::builder()
                .from(from_mailbox)
                .to(to_mailbox)
                .subject(subject)
                .multipart(
                    MultiPart::alternative()
                        .singlepart(SinglePart::html(html_body.to_string()))
                )?;

            mailer.send(email).await?;
            info!("Email sent to {}", to);
        } else {
            warn!("Email service not configured, would send to {}: {}", to, subject);
            // In development, log the email content
            tracing::debug!("Email to {}: {}", to, html_body);
        }

        Ok(())
    }
}

/// Verification token repository (in-memory for now, could use Redis)
use std::collections::HashMap;
use std::sync::RwLock;
use lazy_static::lazy_static;

lazy_static! {
    static ref VERIFICATION_TOKENS: RwLock<HashMap<String, (Uuid, DateTime<Utc>)>> = RwLock::new(HashMap::new());
    static ref PASSWORD_RESET_TOKENS: RwLock<HashMap<String, (Uuid, DateTime<Utc>)>> = RwLock::new(HashMap::new());
}

/// Generate verification token
pub fn generate_verification_token(user_id: Uuid) -> String {
    let token = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + Duration::hours(24);
    VERIFICATION_TOKENS.write().unwrap().insert(token.clone(), (user_id, expires_at));
    token
}

/// Verify email token
pub fn verify_email_token(token: &str) -> Option<Uuid> {
    let mut tokens = VERIFICATION_TOKENS.write().unwrap();
    if let Some((user_id, expires_at)) = tokens.get(token) {
        if *expires_at > Utc::now() {
            let user_id = *user_id;
            tokens.remove(token);
            return Some(user_id);
        }
    }
    None
}

/// Generate password reset token
pub fn generate_password_reset_token(user_id: Uuid) -> String {
    let token = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + Duration::hours(1);
    PASSWORD_RESET_TOKENS.write().unwrap().insert(token.clone(), (user_id, expires_at));
    token
}

/// Verify password reset token
pub fn verify_password_reset_token(token: &str) -> Option<Uuid> {
    let mut tokens = PASSWORD_RESET_TOKENS.write().unwrap();
    if let Some((user_id, expires_at)) = tokens.get(token) {
        if *expires_at > Utc::now() {
            let user_id = *user_id;
            tokens.remove(token);
            return Some(user_id);
        }
    }
    None
}

/// Clean expired tokens (call periodically)
pub fn clean_expired_tokens() {
    let now = Utc::now();
    VERIFICATION_TOKENS.write().unwrap().retain(|_, (_, exp)| *exp > now);
    PASSWORD_RESET_TOKENS.write().unwrap().retain(|_, (_, exp)| *exp > now);
}