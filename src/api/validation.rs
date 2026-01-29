//! Input Validation and Sanitization
//!
//! Validates and sanitizes all inputs before cryptographic operations.
//! Reference: DEVELOPMENT-PLAN.md Phase 3.1 - Input Validation/Sanitization

use super::error::{ApiError, ApiResult};
use super::{MAX_ENTRY_NAME_LENGTH, MAX_PASSWORD_LENGTH, MAX_PATH_LENGTH};

/// Platform-specific file size limits (in bytes)
pub mod limits {
    /// Desktop: unlimited (effectively capped by storage)
    pub const DESKTOP_MAX_FILE_SIZE: u64 = u64::MAX;

    /// Mobile: 4GB limit
    pub const MOBILE_MAX_FILE_SIZE: u64 = 4 * 1024 * 1024 * 1024;

    /// Web/WASM: 100MB limit (per ARCHITECTURE-FREEZE-v1.md §3.3)
    pub const WEB_MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;
}

/// Validate password input
///
/// # Rules
/// - Must not be empty
/// - Must not exceed MAX_PASSWORD_LENGTH
/// - Must be valid UTF-8 (already guaranteed by String)
pub fn validate_password(password: &str) -> ApiResult<()> {
    if password.is_empty() {
        return Err(ApiError::InvalidInput("Password cannot be empty".to_string()));
    }

    if password.len() > MAX_PASSWORD_LENGTH {
        return Err(ApiError::InvalidInput(format!(
            "Password length exceeds maximum of {} bytes",
            MAX_PASSWORD_LENGTH
        )));
    }

    Ok(())
}

/// Validate vault path
///
/// # Rules
/// - Must not be empty
/// - Must not exceed MAX_PATH_LENGTH
/// - Must have .vault or .vpad extension
pub fn validate_vault_path(path: &str) -> ApiResult<()> {
    if path.is_empty() {
        return Err(ApiError::InvalidInput("Path cannot be empty".to_string()));
    }

    if path.len() > MAX_PATH_LENGTH {
        return Err(ApiError::InvalidInput(format!(
            "Path length exceeds maximum of {} characters",
            MAX_PATH_LENGTH
        )));
    }

    if !path.ends_with(".vault") && !path.ends_with(".vpad") {
        return Err(ApiError::InvalidInput(
            "Vault file must have .vault or .vpad extension".to_string(),
        ));
    }

    Ok(())
}

/// Validate entry name
///
/// # Rules
/// - Must not be empty
/// - Must not exceed MAX_ENTRY_NAME_LENGTH
/// - Must not contain path separators
/// - Must not be "." or ".."
pub fn validate_entry_name(name: &str) -> ApiResult<()> {
    if name.is_empty() {
        return Err(ApiError::InvalidInput("Entry name cannot be empty".to_string()));
    }

    if name.len() > MAX_ENTRY_NAME_LENGTH {
        return Err(ApiError::InvalidInput(format!(
            "Entry name exceeds maximum of {} characters",
            MAX_ENTRY_NAME_LENGTH
        )));
    }

    if name.contains('/') || name.contains('\\') {
        return Err(ApiError::InvalidInput(
            "Entry name cannot contain path separators".to_string(),
        ));
    }

    if name == "." || name == ".." {
        return Err(ApiError::InvalidInput(
            "Entry name cannot be '.' or '..'".to_string(),
        ));
    }

    Ok(())
}

/// Validate file size for platform
///
/// # Platform Limits
/// - Desktop: unlimited
/// - Mobile: 4GB
/// - Web: 100MB
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Desktop,
    Mobile,
    Web,
}

pub fn validate_file_size(size: u64, platform: Platform) -> ApiResult<()> {
    let max_size = match platform {
        Platform::Desktop => limits::DESKTOP_MAX_FILE_SIZE,
        Platform::Mobile => limits::MOBILE_MAX_FILE_SIZE,
        Platform::Web => limits::WEB_MAX_FILE_SIZE,
    };

    if size > max_size {
        return Err(ApiError::FileSizeExceeded {
            max: max_size,
            actual: size,
        });
    }

    Ok(())
}

/// Sanitize entry name (remove leading/trailing whitespace, normalize Unicode)
pub fn sanitize_entry_name(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;

    // Trim whitespace
    let trimmed = name.trim();

    // Normalize to NFKC (per 03-cross-platform-i18n.md §1.2)
    trimmed.nfkc().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_password() {
        assert!(validate_password("valid_password").is_ok());
        assert!(validate_password("").is_err());
        assert!(validate_password(&"a".repeat(MAX_PASSWORD_LENGTH + 1)).is_err());
    }

    #[test]
    fn test_validate_vault_path() {
        assert!(validate_vault_path("test.vault").is_ok());
        assert!(validate_vault_path("/path/to/test.vault").is_ok());
        assert!(validate_vault_path("test.txt").is_err());
        assert!(validate_vault_path("").is_err());
    }

    #[test]
    fn test_validate_entry_name() {
        assert!(validate_entry_name("My Note").is_ok());
        assert!(validate_entry_name("照片.jpg").is_ok()); // Chinese characters
        assert!(validate_entry_name("").is_err());
        assert!(validate_entry_name("path/to/file").is_err());
        assert!(validate_entry_name(".").is_err());
        assert!(validate_entry_name("..").is_err());
    }

    #[test]
    fn test_validate_file_size() {
        // Desktop allows any size
        assert!(validate_file_size(u64::MAX - 1, Platform::Desktop).is_ok());

        // Mobile limited to 4GB
        assert!(validate_file_size(4 * 1024 * 1024 * 1024, Platform::Mobile).is_ok());
        assert!(validate_file_size(5 * 1024 * 1024 * 1024, Platform::Mobile).is_err());

        // Web limited to 100MB
        assert!(validate_file_size(100 * 1024 * 1024, Platform::Web).is_ok());
        assert!(validate_file_size(101 * 1024 * 1024, Platform::Web).is_err());
    }

    #[test]
    fn test_sanitize_entry_name() {
        assert_eq!(sanitize_entry_name("  test  "), "test");
        assert_eq!(sanitize_entry_name("ﬁle"), "file"); // Ligature normalization
    }
}
