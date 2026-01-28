//! Cryptographic key types with secure memory handling
//!
//! Implements type-safe key wrappers with automatic zeroization

use secrecy::{Secret, ExposeSecret, Zeroize, CloneableSecret};
use crate::crypto::kdf::MASTER_KEY_SIZE;

/// Wrapper for zeroizing byte arrays
#[derive(Clone)]
pub struct SecretBytes(pub [u8; MASTER_KEY_SIZE]);

impl CloneableSecret for SecretBytes {}

impl Zeroize for SecretBytes {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl Drop for SecretBytes {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl From<[u8; MASTER_KEY_SIZE]> for SecretBytes {
    fn from(bytes: [u8; MASTER_KEY_SIZE]) -> Self {
        SecretBytes(bytes)
    }
}

impl std::fmt::Debug for SecretBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SecretBytes([REDACTED])")
    }
}

/// Master key derived from password via Argon2id
///
/// This is the root of the key hierarchy and must be protected carefully.
#[derive(Clone)]
pub struct MasterKey {
    inner: Secret<SecretBytes>,
}

impl MasterKey {
    /// Create a new master key from raw bytes
    pub fn new(bytes: [u8; MASTER_KEY_SIZE]) -> Self {
        Self {
            inner: Secret::new(SecretBytes(bytes)),
        }
    }

    /// Expose the secret key bytes (use sparingly)
    pub fn expose_secret(&self) -> &[u8; MASTER_KEY_SIZE] {
        &self.inner.expose_secret().0
    }

    /// Get key size in bytes
    pub const fn size() -> usize {
        MASTER_KEY_SIZE
    }
}

impl std::fmt::Debug for MasterKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MasterKey([REDACTED])")
    }
}

/// Metadata key for encrypting catalog and entry metadata
#[derive(Clone)]
pub struct MetadataKey {
    inner: Secret<SecretBytes>,
}

impl MetadataKey {
    /// Create a new metadata key from raw bytes
    pub fn new(bytes: [u8; MASTER_KEY_SIZE]) -> Self {
        Self {
            inner: Secret::new(SecretBytes(bytes)),
        }
    }

    /// Expose the secret key bytes
    pub fn expose_secret(&self) -> &[u8; MASTER_KEY_SIZE] {
        &self.inner.expose_secret().0
    }
}

impl std::fmt::Debug for MetadataKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MetadataKey([REDACTED])")
    }
}

/// Content key for encrypting actual entry content
#[derive(Clone)]
pub struct ContentKey {
    inner: Secret<SecretBytes>,
}

impl ContentKey {
    /// Create a new content key from raw bytes
    pub fn new(bytes: [u8; MASTER_KEY_SIZE]) -> Self {
        Self {
            inner: Secret::new(SecretBytes(bytes)),
        }
    }

    /// Expose the secret key bytes
    pub fn expose_secret(&self) -> &[u8; MASTER_KEY_SIZE] {
        &self.inner.expose_secret().0
    }
}

impl std::fmt::Debug for ContentKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ContentKey([REDACTED])")
    }
}

/// Index key for blind indexing and encrypted search
#[derive(Clone)]
pub struct IndexKey {
    inner: Secret<SecretBytes>,
}

impl IndexKey {
    /// Create a new index key from raw bytes
    pub fn new(bytes: [u8; MASTER_KEY_SIZE]) -> Self {
        Self {
            inner: Secret::new(SecretBytes(bytes)),
        }
    }

    /// Expose the secret key bytes
    pub fn expose_secret(&self) -> &[u8; MASTER_KEY_SIZE] {
        &self.inner.expose_secret().0
    }
}

impl std::fmt::Debug for IndexKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IndexKey([REDACTED])")
    }
}

/// Key hierarchy container holding all derived keys
pub struct KeyHierarchy {
    pub master: MasterKey,
    pub metadata: MetadataKey,
    pub content: ContentKey,
    pub index: IndexKey,
}

impl KeyHierarchy {
    /// Create a new key hierarchy from a master key
    ///
    /// Derives all sub-keys using BLAKE3-KDF
    pub fn from_master(master_key: [u8; MASTER_KEY_SIZE]) -> crate::Result<Self> {
        let master = MasterKey::new(master_key);
        let (metadata_bytes, content_bytes, index_bytes) = 
            crate::crypto::kdf::derive_subkeys(&master_key)?;

        Ok(Self {
            master,
            metadata: MetadataKey::new(metadata_bytes),
            content: ContentKey::new(content_bytes),
            index: IndexKey::new(index_bytes),
        })
    }

    /// Derive complete key hierarchy from password
    pub fn from_password(
        password: Vec<u8>,
        salt: &[u8],
        params: &crate::crypto::kdf::Argon2Params,
    ) -> crate::Result<Self> {
        let master_key = crate::crypto::kdf::derive_master_key(password, salt, params)?;
        Self::from_master(master_key)
    }
}

impl std::fmt::Debug for KeyHierarchy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyHierarchy")
            .field("master", &self.master)
            .field("metadata", &self.metadata)
            .field("content", &self.content)
            .field("index", &self.index)
            .finish()
    }
}

// Ensure all keys are zeroized on drop
impl Drop for KeyHierarchy {
    fn drop(&mut self) {
        // Keys are automatically zeroized via their Secret wrappers
    }
}

/// Derive a per-entry encryption key from the content key
///
/// Uses BLAKE3-KDF to derive unique keys for each entry based on entry ID.
/// This ensures that each entry has its own encryption key.
///
/// # Arguments
/// * `content_key` - The content encryption key (256 bits)
/// * `entry_id` - Unique entry identifier bytes
///
/// # Returns
/// A 256-bit key for entry encryption
pub fn derive_entry_key(content_key: &[u8; 32], entry_id: &[u8]) -> crate::Result<[u8; 32]> {
    use blake3::Hasher;
    
    let mut hasher = Hasher::new_keyed(content_key);
    hasher.update(b"voidpad.entry.key.v1");
    hasher.update(entry_id);
    
    let hash = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(hash.as_bytes());
    
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_master_key_creation() {
        let bytes = [42u8; MASTER_KEY_SIZE];
        let key = MasterKey::new(bytes);
        
        assert_eq!(key.expose_secret(), &bytes);
        assert_eq!(MasterKey::size(), MASTER_KEY_SIZE);
    }

    #[test]
    fn test_key_hierarchy_from_master() {
        let master_bytes = [123u8; MASTER_KEY_SIZE];
        let hierarchy = KeyHierarchy::from_master(master_bytes).unwrap();

        // Verify all keys exist
        assert_eq!(hierarchy.master.expose_secret(), &master_bytes);
        
        // Sub-keys should be different from master
        assert_ne!(hierarchy.metadata.expose_secret(), &master_bytes);
        assert_ne!(hierarchy.content.expose_secret(), &master_bytes);
        assert_ne!(hierarchy.index.expose_secret(), &master_bytes);

        // All sub-keys should be different from each other
        assert_ne!(
            hierarchy.metadata.expose_secret(),
            hierarchy.content.expose_secret()
        );
        assert_ne!(
            hierarchy.metadata.expose_secret(),
            hierarchy.index.expose_secret()
        );
        assert_ne!(
            hierarchy.content.expose_secret(),
            hierarchy.index.expose_secret()
        );
    }

    #[test]
    fn test_key_hierarchy_from_password() {
        let password = b"test_password_123".to_vec();
        let salt = [0u8; 32];
        let params = crate::crypto::kdf::Argon2Params::web(); // Use fast params for testing

        let hierarchy = KeyHierarchy::from_password(password, &salt, &params).unwrap();

        // Verify keys are generated
        let master = hierarchy.master.expose_secret();
        assert!(master.iter().any(|&b| b != 0));
    }

    #[test]
    fn test_key_debug_redaction() {
        let key = MasterKey::new([255u8; MASTER_KEY_SIZE]);
        let debug_str = format!("{:?}", key);
        
        assert!(debug_str.contains("REDACTED"));
        assert!(!debug_str.contains("255"));
    }
}
