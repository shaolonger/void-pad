//! API Error Types
//!
//! Provides error translation from internal errors to public API errors.
//! Reference: DEVELOPMENT-PLAN.md Phase 3.1 - Error Translation

use std::fmt;

/// Public API error type for all platforms
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    /// Invalid input parameters
    InvalidInput(String),

    /// Vault file not found
    VaultNotFound,

    /// Wrong password
    AuthenticationFailed,

    /// Vault is locked (unlock required)
    VaultLocked,

    /// Vault is already unlocked
    VaultAlreadyUnlocked,
    
    /// Too many failed password attempts, must wait before trying again
    TooManyFailedAttempts,

    /// Cryptographic operation failed
    CryptoError(String),

    /// Storage I/O error
    StorageError(String),

    /// Entry not found
    EntryNotFound,

    /// Entry already exists
    EntryAlreadyExists,

    /// Operation not supported on this platform
    NotSupported(String),

    /// File size exceeds platform limit
    FileSizeExceeded { max: u64, actual: u64 },

    /// Memory allocation failed
    OutOfMemory,

    /// Corrupted vault data
    DataCorruption(String),

    /// Internal error (should not leak internal details)
    InternalError,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            Self::VaultNotFound => write!(f, "Vault file not found"),
            Self::AuthenticationFailed => write!(f, "Authentication failed: wrong password"),
            Self::VaultLocked => write!(f, "Vault is locked, unlock required"),
            Self::VaultAlreadyUnlocked => write!(f, "Vault is already unlocked"),
            Self::TooManyFailedAttempts => write!(f, "Too many failed attempts, please wait before trying again"),
            Self::CryptoError(msg) => write!(f, "Cryptographic error: {}", msg),
            Self::StorageError(msg) => write!(f, "Storage error: {}", msg),
            Self::EntryNotFound => write!(f, "Entry not found"),
            Self::EntryAlreadyExists => write!(f, "Entry already exists"),
            Self::NotSupported(feature) => write!(f, "Feature not supported: {}", feature),
            Self::FileSizeExceeded { max, actual } => {
                write!(f, "File size {} exceeds platform limit {}", actual, max)
            }
            Self::OutOfMemory => write!(f, "Memory allocation failed"),
            Self::DataCorruption(msg) => write!(f, "Data corruption detected: {}", msg),
            Self::InternalError => write!(f, "Internal error occurred"),
        }
    }
}

impl std::error::Error for ApiError {}

/// Result type for API operations
pub type ApiResult<T> = Result<T, ApiError>;

/// Convert internal errors to API errors (prevents leaking internal details)
impl From<crate::Error> for ApiError {
    fn from(err: crate::Error) -> Self {
        match err {
            crate::Error::Io(_) => ApiError::StorageError("I/O error".to_string()),
            crate::Error::Crypto(_) => ApiError::CryptoError("Crypto operation failed".to_string()),
            crate::Error::InvalidInput(_) => ApiError::InvalidInput("Invalid input".to_string()),
            crate::Error::InvalidVaultFormat(_) => ApiError::DataCorruption("Invalid file format".to_string()),
            crate::Error::AuthenticationFailed => ApiError::AuthenticationFailed,
            crate::Error::EntryNotFound(_) => ApiError::EntryNotFound,
            crate::Error::SerializationError(_) => {
                ApiError::DataCorruption("Serialization failed".to_string())
            }
            crate::Error::InvalidChunk(_) => {
                ApiError::DataCorruption("Invalid chunk data".to_string())
            }
            // Don't leak internal details for generic errors
            _ => ApiError::InternalError,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        assert_eq!(
            ApiError::VaultNotFound.to_string(),
            "Vault file not found"
        );
        assert_eq!(
            ApiError::AuthenticationFailed.to_string(),
            "Authentication failed: wrong password"
        );
    }

    #[test]
    fn test_error_conversion() {
        let internal_err = crate::Error::AuthenticationFailed;
        let api_err: ApiError = internal_err.into();
        assert_eq!(api_err, ApiError::AuthenticationFailed);
    }
}
