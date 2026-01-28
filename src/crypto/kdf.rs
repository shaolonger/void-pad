//! Key Derivation Functions (KDF)
//!
//! Implements:
//! - Argon2id for master key derivation from password
//! - BLAKE3-KDF for sub-key derivation
//!
//! Reference: 01-security-architecture.md §1.3

use crate::{Error, Result};
use argon2::{
    Argon2, Algorithm, Version, Params,
};
use blake3;
use zeroize::Zeroize;

/// Master key size in bytes (256-bit)
pub const MASTER_KEY_SIZE: usize = 32;

/// Salt size in bytes (256-bit)
pub const SALT_SIZE: usize = 32;

/// Platform-specific Argon2id parameters
#[derive(Debug, Clone)]
pub struct Argon2Params {
    /// Memory size in KB
    pub memory_kb: u32,
    /// Number of iterations
    pub iterations: u32,
    /// Degree of parallelism
    pub parallelism: u32,
}

impl Default for Argon2Params {
    /// Default parameters for desktop platforms
    /// Memory: 256 MB, Time: 4 iterations, Parallelism: 4
    fn default() -> Self {
        Self {
            memory_kb: 256 * 1024, // 256 MB
            iterations: 4,
            parallelism: 4,
        }
    }
}

impl Argon2Params {
    /// Reduced parameters for mobile platforms (64-128 MB)
    pub fn mobile() -> Self {
        Self {
            memory_kb: 128 * 1024, // 128 MB
            iterations: 3,
            parallelism: 2,
        }
    }

    /// Minimal parameters for web/WASM (64 MB, per ARCHITECTURE-FREEZE-v1.md §3.3)
    pub fn web() -> Self {
        Self {
            memory_kb: 64 * 1024, // 64 MB
            iterations: 8,
            parallelism: 1,
        }
    }
}

/// Derives a master key from password using Argon2id
///
/// # Arguments
/// * `password` - User password (will be zeroized)
/// * `salt` - 256-bit salt
/// * `params` - Platform-specific Argon2id parameters
///
/// # Security
/// - Uses Argon2id (hybrid mode)
/// - Password is zeroized after use
/// - Constant-time execution where possible
pub fn derive_master_key(
    mut password: Vec<u8>,
    salt: &[u8],
    params: &Argon2Params,
) -> Result<[u8; MASTER_KEY_SIZE]> {
    // Validate salt length
    if salt.len() != SALT_SIZE {
        return Err(Error::InvalidInput(format!(
            "Invalid salt length: expected {}, got {}",
            SALT_SIZE,
            salt.len()
        )));
    }

    // Validate password is not empty
    if password.is_empty() {
        return Err(Error::InvalidInput("Password cannot be empty".to_string()));
    }

    // Create Argon2id parameters
    let argon2_params = Params::new(
        params.memory_kb,
        params.iterations,
        params.parallelism,
        Some(MASTER_KEY_SIZE),
    )
    .map_err(|e| Error::KeyDerivation(format!("Invalid Argon2 parameters: {}", e)))?;

    // Create Argon2 instance with Argon2id algorithm
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon2_params);

    // Prepare output buffer
    let mut output = [0u8; MASTER_KEY_SIZE];

    // Derive key using low-level API to avoid allocations
    argon2
        .hash_password_into(&password, salt, &mut output)
        .map_err(|e| Error::KeyDerivation(format!("Argon2 derivation failed: {}", e)))?;

    // Zeroize password immediately after use
    password.zeroize();

    Ok(output)
}

/// Context identifiers for BLAKE3-KDF sub-key derivation
pub const CONTEXT_METADATA: &str = "voidpad_metadata_key_v1";
pub const CONTEXT_CONTENT: &str = "voidpad_content_key_v1";
pub const CONTEXT_INDEX: &str = "voidpad_index_key_v1";

/// Derives a sub-key from master key using BLAKE3-KDF
///
/// # Arguments
/// * `master_key` - The master key derived from password
/// * `context` - Context string for domain separation
///
/// # Security
/// - Uses BLAKE3 in keyed mode for key derivation
/// - Context strings provide domain separation
/// - Output is 256-bit (32 bytes)
pub fn derive_subkey(
    master_key: &[u8; MASTER_KEY_SIZE],
    context: &str,
) -> Result<[u8; MASTER_KEY_SIZE]> {
    // Validate context is not empty
    if context.is_empty() {
        return Err(Error::InvalidInput("Context cannot be empty".to_string()));
    }

    // Use BLAKE3 in keyed mode for derivation
    let mut hasher = blake3::Hasher::new_keyed(master_key);
    hasher.update(context.as_bytes());
    
    let hash = hasher.finalize();
    let mut output = [0u8; MASTER_KEY_SIZE];
    output.copy_from_slice(&hash.as_bytes()[..MASTER_KEY_SIZE]);

    Ok(output)
}

/// Derives all three sub-keys from master key
///
/// Returns (metadata_key, content_key, index_key)
pub fn derive_subkeys(
    master_key: &[u8; MASTER_KEY_SIZE],
) -> Result<([u8; MASTER_KEY_SIZE], [u8; MASTER_KEY_SIZE], [u8; MASTER_KEY_SIZE])> {
    let metadata_key = derive_subkey(master_key, CONTEXT_METADATA)?;
    let content_key = derive_subkey(master_key, CONTEXT_CONTENT)?;
    let index_key = derive_subkey(master_key, CONTEXT_INDEX)?;

    Ok((metadata_key, content_key, index_key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derive_master_key_basic() {
        let password = b"test_password_12345".to_vec();
        let salt = [0u8; SALT_SIZE];
        let params = Argon2Params::default();

        let result = derive_master_key(password, &salt, &params);
        assert!(result.is_ok());
        
        let key = result.unwrap();
        assert_eq!(key.len(), MASTER_KEY_SIZE);
        // Key should not be all zeros
        assert!(key.iter().any(|&b| b != 0));
    }

    #[test]
    fn test_derive_master_key_deterministic() {
        let password = b"deterministic_test".to_vec();
        let salt = [42u8; SALT_SIZE];
        let params = Argon2Params::default();

        let key1 = derive_master_key(password.clone(), &salt, &params).unwrap();
        let key2 = derive_master_key(password.clone(), &salt, &params).unwrap();

        assert_eq!(key1, key2, "Same password and salt should produce same key");
    }

    #[test]
    fn test_derive_master_key_different_salts() {
        let password = b"test_password".to_vec();
        let salt1 = [1u8; SALT_SIZE];
        let salt2 = [2u8; SALT_SIZE];
        let params = Argon2Params::default();

        let key1 = derive_master_key(password.clone(), &salt1, &params).unwrap();
        let key2 = derive_master_key(password.clone(), &salt2, &params).unwrap();

        assert_ne!(key1, key2, "Different salts should produce different keys");
    }

    #[test]
    fn test_derive_master_key_invalid_salt() {
        let password = b"test".to_vec();
        let short_salt = [0u8; 16]; // Wrong size
        let params = Argon2Params::default();

        let result = derive_master_key(password, &short_salt, &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_derive_master_key_empty_password() {
        let password = Vec::new();
        let salt = [0u8; SALT_SIZE];
        let params = Argon2Params::default();

        let result = derive_master_key(password, &salt, &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_derive_subkey_basic() {
        let master_key = [42u8; MASTER_KEY_SIZE];
        
        let result = derive_subkey(&master_key, CONTEXT_METADATA);
        assert!(result.is_ok());
        
        let subkey = result.unwrap();
        assert_eq!(subkey.len(), MASTER_KEY_SIZE);
        assert_ne!(subkey, master_key, "Subkey should differ from master key");
    }

    #[test]
    fn test_derive_subkey_different_contexts() {
        let master_key = [42u8; MASTER_KEY_SIZE];
        
        let metadata_key = derive_subkey(&master_key, CONTEXT_METADATA).unwrap();
        let content_key = derive_subkey(&master_key, CONTEXT_CONTENT).unwrap();
        let index_key = derive_subkey(&master_key, CONTEXT_INDEX).unwrap();

        // All keys should be different
        assert_ne!(metadata_key, content_key);
        assert_ne!(metadata_key, index_key);
        assert_ne!(content_key, index_key);
    }

    #[test]
    fn test_derive_subkeys_all() {
        let master_key = [123u8; MASTER_KEY_SIZE];
        
        let result = derive_subkeys(&master_key);
        assert!(result.is_ok());
        
        let (metadata, content, index) = result.unwrap();
        
        // All should be different from each other
        assert_ne!(metadata, content);
        assert_ne!(metadata, index);
        assert_ne!(content, index);
        
        // None should equal the master key
        assert_ne!(metadata, master_key);
        assert_ne!(content, master_key);
        assert_ne!(index, master_key);
    }

    #[test]
    fn test_platform_params() {
        let desktop = Argon2Params::default();
        let mobile = Argon2Params::mobile();
        let web = Argon2Params::web();

        // Desktop should have most resources
        assert!(desktop.memory_kb >= mobile.memory_kb);
        assert!(mobile.memory_kb >= web.memory_kb);

        // Web should use specific parameters from spec
        assert_eq!(web.memory_kb, 64 * 1024);
        assert_eq!(web.iterations, 8);
        assert_eq!(web.parallelism, 1);
    }
}
