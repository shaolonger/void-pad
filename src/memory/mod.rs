//! Secure memory handling module
//!
//! Implements Phase 1.3: Secure Memory Handling
//! Platform-specific memory protection with fallback strategies

pub mod secure_buffer;

#[cfg(unix)]
mod unix;

#[cfg(windows)]
mod windows;

pub use secure_buffer::SecureBuffer;

/// Memory locking policy when mlock fails
/// Per AUDIT-REPORT.md §SI-04: warn + continue
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MlockPolicy {
    /// Warn the user but continue (recommended)
    WarnAndContinue,
    /// Fail the operation
    Strict,
}

impl Default for MlockPolicy {
    fn default() -> Self {
        // Per architecture docs: warn + continue
        MlockPolicy::WarnAndContinue
    }
}
