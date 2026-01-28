//! VoidPad Public API Layer (Facade)
//!
//! This module provides the public-facing API for all platform integrations:
//! - Desktop (Tauri C-FFI)
//! - Mobile (Flutter Dart-FFI)
//! - Web (WASM JS-FFI)
//!
//! Reference: 05-deliverables-summary.md §1 - Facade Layer

pub mod error;
pub mod session;
pub mod validation;
pub mod security;

// Re-exports for public API
pub use error::{ApiError, ApiResult};
pub use session::{Session, SessionConfig, SessionState};
pub use security::{
    FailedAttemptTracker, AutoLockConfig, AutoLock, 
    ClipboardConfig, ClipboardManager
};

/// API version following semantic versioning
pub const API_VERSION: &str = "1.0.0";

/// Maximum password length (for memory safety)
pub const MAX_PASSWORD_LENGTH: usize = 1024;

/// Maximum entry name length
pub const MAX_ENTRY_NAME_LENGTH: usize = 512;

/// Maximum vault path length
pub const MAX_PATH_LENGTH: usize = 4096;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_version() {
        assert!(!API_VERSION.is_empty());
    }
}
