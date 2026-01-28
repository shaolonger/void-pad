//! Error types for VoidPad Core
//!
//! Comprehensive error handling following security-first principles

use thiserror::Error;

/// Result type alias for VoidPad operations
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for VoidPad Core
#[derive(Error, Debug)]
pub enum Error {
    /// Cryptographic operation errors
    #[error("Cryptographic error: {0}")]
    Crypto(#[from] CryptoError),

    /// Memory management errors
    #[error("Memory error: {0}")]
    Memory(#[from] MemoryError),

    /// Key derivation errors
    #[error("Key derivation error: {0}")]
    KeyDerivation(String),

    /// Encryption/Decryption errors
    #[error("Encryption error: {0}")]
    Encryption(String),

    /// Decryption errors with authentication failure
    #[error("Decryption failed: authentication error")]
    AuthenticationFailed,

    /// Invalid input parameters
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// I/O errors
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    // Storage Layer errors (Phase 2)
    /// Invalid vault format
    #[error("Invalid vault format: {0}")]
    InvalidVaultFormat(String),

    /// Invalid chunk data
    #[error("Invalid chunk: {0}")]
    InvalidChunk(String),

    /// Entry not found
    #[error("Entry not found: {0}")]
    EntryNotFound(uuid::Uuid),

    /// Invalid entry type
    #[error("Invalid entry type: 0x{0:02X}")]
    InvalidEntryType(u8),

    /// Entry exceeds size limit
    #[error("Entry too large: type=0x{entry_type:02X}, size={size}, limit={limit}")]
    EntryTooLarge {
        entry_type: u8,
        size: usize,
        limit: usize,
    },

    /// Serialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// Journal/WAL errors
    #[error("Invalid journal: {0}")]
    InvalidJournal(String),

    /// Transaction already in progress
    #[error("Transaction already in progress")]
    TransactionInProgress,

    /// No active transaction
    #[error("No active transaction")]
    NoActiveTransaction,
}

/// Cryptographic-specific errors
#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Invalid key length: expected {expected}, got {actual}")]
    InvalidKeyLength { expected: usize, actual: usize },

    #[error("Invalid nonce length: expected {expected}, got {actual}")]
    InvalidNonceLength { expected: usize, actual: usize },

    #[error("MAC verification failed")]
    MacVerificationFailed,

    #[error("Encryption operation failed: {0}")]
    EncryptionFailed(String),

    #[error("Decryption operation failed: {0}")]
    DecryptionFailed(String),

    #[error("Random number generation failed")]
    RngFailed,
}

/// Memory management errors
#[derive(Error, Debug)]
pub enum MemoryError {
    #[error("Memory allocation failed")]
    AllocationFailed,

    #[error("Memory lock failed: {0}")]
    LockFailed(String),

    #[error("Memory protection failed: {0}")]
    ProtectionFailed(String),

    #[error("Buffer size mismatch: expected {expected}, got {actual}")]
    SizeMismatch { expected: usize, actual: usize },
}

// Platform-specific error conversions
impl From<argon2::Error> for Error {
    fn from(err: argon2::Error) -> Self {
        Error::KeyDerivation(err.to_string())
    }
}

impl From<chacha20poly1305::Error> for Error {
    fn from(err: chacha20poly1305::Error) -> Self {
        Error::Encryption(err.to_string())
    }
}
