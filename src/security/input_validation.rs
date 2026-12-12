//! Input validation and sanitization

use serde_json::Value;
use std::collections::HashSet;
use anyhow::{Context, Result};
use validator::Validate;

/// Sanitize HTML to prevent XSS
pub fn sanitize_html(input: &str) -> String {
    // Use a simple allowlist approach
    let mut result = String::with_capacity(input.len());
    let mut in_tag = false;

    for ch in input.chars() {
        match ch {
            '<' => {
                in_tag = true;
                result.push_str("&lt;");
            }
            '>' => {
                in_tag = false;
                result.push_str("&gt;");
            }
            '&' if !in_tag => result.push_str("&amp;"),
            '"' if !in_tag => result.push_str("&quot;"),
            '\'' if !in_tag => result.push_str("&#x27;"),
            '/' if !in_tag => result.push_str("&#x2F;"),
            _ => result.push(ch),
        }
    }

    result
}

/// Sanitize for SQL (additional protection beyond parameterized queries)
pub fn sanitize_sql(input: &str) -> String {
    input
        .replace('\'', "''")
        .replace(';', "")
        .replace("--", "")
        .replace("/*", "")
        .replace("*/", "")
}

/// Validate email format
pub fn validate_email(email: &str) -> Result<()> {
    if email.is_empty() {
        return Err(anyhow::anyhow!("Email is required"));
    }

    if email.len() > 254 {
        return Err(anyhow::anyhow!("Email too long"));
    }

    // Basic email regex
    let email_regex = regex::Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$")?;
    if !email_regex.is_match(email) {
        return Err(anyhow::anyhow!("Invalid email format"));
    }

    Ok(())
}

/// Validate URL format
pub fn validate_url(url: &str) -> Result<()> {
    if url.is_empty() {
        return Err(anyhow::anyhow!("URL is required"));
    }

    if url.len() > 2048 {
        return Err(anyhow::anyhow!("URL too long"));
    }

    let url_regex = regex::Regex::new(r"^https?://[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}(/.*)?$")?;
    if !url_regex.is_match(url) {
        return Err(anyhow::anyhow!("Invalid URL format"));
    }

    Ok(())
}

/// Validate JSON against schema
pub fn validate_json_schema(json: &Value, schema: &Value) -> Result<()> {
    // This is a simplified validation - in production use jsonschema crate
    if !json.is_object() {
        return Err(anyhow::anyhow!("JSON must be an object"));
    }

    // Check required fields
    if let Some(required) = schema.get("required").and_then(|r| r.as_array()) {
        for field in required {
            if let Some(field_name) = field.as_str() {
                if !json.get(field_name).is_some() {
                    return Err(anyhow::anyhow!("Missing required field: {}", field_name));
                }
            }
        }
    }

    Ok(())
}

/// Sanitize filename for safe storage
pub fn sanitize_filename(filename: &str) -> String {
    filename
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect::<String>()
        .chars()
        .take(255)
        .collect()
}

/// Validate pagination parameters
pub fn validate_pagination(limit: Option<u32>, cursor: Option<&str>) -> Result<(u32, Option<String>)> {
    let limit = limit.unwrap_or(20).clamp(1, 100);
    let cursor = cursor.map(|c| c.to_string());

    if let Some(ref c) = cursor {
        if c.len() > 100 {
            return Err(anyhow::anyhow!("Cursor too long"));
        }
        // Validate UUID format if provided
        if uuid::Uuid::parse_str(c).is_err() {
            return Err(anyhow::anyhow!("Invalid cursor format"));
        }
    }

    Ok((limit, cursor))
}

/// Validate price in cents
pub fn validate_price_cents(price: i64) -> Result<()> {
    if price < 0 {
        return Err(anyhow::anyhow!("Price cannot be negative"));
    }
    if price > 999_999_999 { // $9,999,999.99 max
        return Err(anyhow::anyhow!("Price too high"));
    }
    Ok(())
}

/// Validate quantity
pub fn validate_quantity(qty: i32) -> Result<()> {
    if qty <= 0 {
        return Err(anyhow::anyhow!("Quantity must be positive"));
    }
    if qty > 10000 {
        return Err(anyhow::anyhow!("Quantity too high"));
    }
    Ok(())
}

/// Validate UUID string
pub fn validate_uuid(uuid_str: &str) -> Result<uuid::Uuid> {
    uuid::Uuid::parse_str(uuid_str)
        .map_err(|_| anyhow::anyhow!("Invalid UUID format"))
}

/// Content Security Policy nonce generator
pub fn generate_csp_nonce() -> String {
    use rand::RngCore;
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Allowed HTML tags for markdown rendering
pub const ALLOWED_HTML_TAGS: &[&str] = &[
    "p", "br", "strong", "em", "u", "s", "code", "pre",
    "h1", "h2", "h3", "h4", "h5", "h6",
    "ul", "ol", "li", "blockquote", "a", "img",
    "table", "thead", "tbody", "tr", "th", "td",
];

/// Allowed HTML attributes
pub const ALLOWED_HTML_ATTRS: &[&str] = &[
    "href", "src", "alt", "title", "class", "id", "style",
];