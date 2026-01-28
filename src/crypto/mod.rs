//! Cryptographic operations module
//!
//! Implements Phase 1.1 and 1.2 of the development plan:
//! - Key Derivation & Management
//! - Symmetric Encryption

pub mod kdf;
pub mod encryption;
pub mod keys;

// Re-exports
pub use kdf::{derive_master_key, derive_subkeys};
pub use encryption::{encrypt_chunk, decrypt_chunk, generate_nonce};
pub use keys::{MasterKey, MetadataKey, ContentKey, IndexKey};
