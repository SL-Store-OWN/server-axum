//! Path traversal protection

use std::path::{Path, PathBuf};
use anyhow::{Context, Result};

/// Normalize and validate a path to prevent traversal attacks
pub fn validate_path(base_dir: &Path, requested_path: &str) -> Result<PathBuf> {
    let requested = Path::new(requested_path);

    // Reject absolute paths
    if requested.is_absolute() {
        return Err(anyhow::anyhow!("Absolute paths not allowed"));
    }

    // Normalize path (resolve . and ..)
    let normalized = normalize_path(requested)?;

    // Check for path traversal attempts
    if has_traversal(&normalized) {
        return Err(anyhow::anyhow!("Path traversal detected"));
    }

    // Join with base directory
    let full_path = base_dir.join(&normalized);

    // Ensure the resolved path is within base directory
    let canonical_base = base_dir.canonicalize()
        .context("Failed to canonicalize base directory")?;
    let canonical_full = full_path.canonicalize()
        .context("Failed to canonicalize requested path")?;

    if !canonical_full.starts_with(&canonical_base) {
        return Err(anyhow::anyhow!("Path escapes base directory"));
    }

    Ok(full_path)
}

/// Normalize a path by resolving . and .. components
fn normalize_path(path: &Path) -> Result<PathBuf> {
    let mut components = Vec::new();

    for component in path.components() {
        match component {
            std::path::Component::Normal(name) => {
                components.push(name.to_os_string());
            }
            std::path::Component::ParentDir => {
                if components.is_empty() {
                    return Err(anyhow::anyhow!("Path escapes root"));
                }
                components.pop();
            }
            std::path::Component::CurDir => {
                // Skip current directory references
            }
            std::path::Component::RootDir => {
                return Err(anyhow::anyhow!("Absolute paths not allowed"));
            }
            std::path::Component::Prefix(_) => {
                return Err(anyhow::anyhow!("Windows prefixes not allowed"));
            }
        }
    }

    let mut normalized = PathBuf::new();
    for comp in components {
        normalized.push(comp);
    }

    Ok(normalized)
}

/// Check if path contains traversal attempts
fn has_traversal(path: &Path) -> bool {
    for component in path.components() {
        if matches!(component, std::path::Component::ParentDir) {
            return true;
        }
    }
    false
}

/// Validate file upload filename
pub fn validate_filename(filename: &str) -> Result<String> {
    // Reject empty
    if filename.is_empty() {
        return Err(anyhow::anyhow!("Empty filename"));
    }

    // Reject too long
    if filename.len() > 255 {
        return Err(anyhow::anyhow!("Filename too long"));
    }

    // Reject path traversal
    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return Err(anyhow::anyhow!("Invalid characters in filename"));
    }

    // Reject control characters
    if filename.chars().any(|c| c.is_control()) {
        return Err(anyhow::anyhow!("Control characters not allowed"));
    }

    // Reject reserved names (Windows)
    let reserved = ["CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4",
                    "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2",
                    "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9"];
    let upper = filename.to_uppercase();
    if reserved.iter().any(|r| upper.starts_with(r)) {
        return Err(anyhow::anyhow!("Reserved filename"));
    }

    Ok(filename.to_string())
}

/// Generate safe random filename for uploads
pub fn generate_safe_filename(original: &str) -> String {
    use uuid::Uuid;
    let ext = Path::new(original)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let uuid = Uuid::new_v4();
    if ext.is_empty() {
        uuid.to_string()
    } else {
        format!("{}.{}", uuid, ext)
    }
}