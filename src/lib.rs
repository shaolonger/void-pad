//! VoidPad Core - Cryptographic Engine and Storage Layer
//!
//! Phase 1: Core Cryptographic Engine implementation
//! Phase 2: Storage Layer implementation
//! Phase 3: Platform Integration (API/FFI Layer)
//! Following the architecture specified in docs/architecture/

// Module declarations
pub mod api;
pub mod crypto;
pub mod error;
pub mod memory;
pub mod storage;
pub mod streaming;
pub mod sync;

// Re-exports for convenience
pub use error::{Error, Result};

// Public API re-exports for platform integrations
pub use api::{
    ApiError, ApiResult, Session, SessionConfig, SessionState, API_VERSION,
};

/// Library version following the development plan
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
}
