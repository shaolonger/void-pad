//! Vault File Format Implementation
//!
//! Implements the vault header structure with:
//! - Magic number (8 bytes): "VOIDPAD\0"
//! - Version (u16)
//! - Flags (u16)
//! - Salt (32 bytes / 256 bits)
//! - Reserved space for Ed25519 signature (64 bytes)
//! - Monotonic counter for rollback protection
//! - Encrypted header extensions
//!
//! Reference: DEVELOPMENT-PLAN.md §2.1

use crate::{Error, Result};

/// Magic number identifying VoidPad vault files
pub const VAULT_MAGIC: &[u8; 8] = b"VOIDPAD\0";

/// Current vault format version
pub const VAULT_VERSION: u16 = 1;

/// Salt size in bytes (256 bits)
pub const SALT_SIZE: usize = 32;

/// Signature size in bytes (Ed25519)
pub const SIGNATURE_SIZE: usize = 64;

/// Vault feature flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultFlags(u16);

impl VaultFlags {
    /// No special features enabled
    pub const NONE: Self = Self(0);
    
    /// Duress mode is enabled
    pub const DURESS_ENABLED: Self = Self(1 << 0);
    
    /// Compression is enabled
    pub const COMPRESSION_ENABLED: Self = Self(1 << 1);
    
    /// Signature verification is enabled (v2+)
    pub const SIGNATURE_ENABLED: Self = Self(1 << 2);
    
    /// Create flags from raw value
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }
    
    /// Get raw flag value
    pub const fn bits(&self) -> u16 {
        self.0
    }
    
    /// Check if a flag is set
    pub const fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
    
    /// Set a flag
    pub fn set(&mut self, other: Self) {
        self.0 |= other.0;
    }
    
    /// Clear a flag
    pub fn clear(&mut self, other: Self) {
        self.0 &= !other.0;
    }
}

impl Default for VaultFlags {
    fn default() -> Self {
        Self::NONE
    }
}

/// Vault header structure
///
/// Layout (v1):
/// ```text
/// Offset | Size | Field
/// -------|------|------
/// 0      | 8    | Magic ("VOIDPAD\0")
/// 8      | 2    | Version (u16, little-endian)
/// 10     | 2    | Flags (u16, little-endian)
/// 12     | 4    | Header size (u32, little-endian)
/// 16     | 32   | Salt (256 bits)
/// 48     | 8    | Monotonic counter (u64, little-endian)
/// 56     | 64   | Ed25519 signature (reserved, all zeros in v1)
/// 120    | 8    | Encrypted header extension offset (u64)
/// 128    | 8    | Encrypted header extension length (u64)
/// 136    | ...  | Reserved for future use
/// ```
#[derive(Debug, Clone)]
pub struct VaultHeader {
    /// Format version
    pub version: u16,
    
    /// Feature flags
    pub flags: VaultFlags,
    
    /// KDF salt (32 bytes)
    pub salt: [u8; SALT_SIZE],
    
    /// Monotonic counter for rollback protection
    pub counter: u64,
    
    /// Ed25519 signature (reserved for v2+)
    pub signature: [u8; SIGNATURE_SIZE],
    
    /// Offset to encrypted header extensions
    pub ext_offset: u64,
    
    /// Length of encrypted header extensions
    pub ext_length: u64,
}

impl VaultHeader {
    /// Minimum header size in bytes
    pub const MIN_SIZE: usize = 256;
    
    /// Create a new vault header with random salt
    pub fn new(flags: VaultFlags) -> Result<Self> {
        use rand::RngCore;
        
        let mut salt = [0u8; SALT_SIZE];
        rand::thread_rng().fill_bytes(&mut salt);
        
        Ok(Self {
            version: VAULT_VERSION,
            flags,
            salt,
            counter: 0,
            signature: [0u8; SIGNATURE_SIZE],
            ext_offset: 0,
            ext_length: 0,
        })
    }
    
    /// Parse header from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < Self::MIN_SIZE {
            return Err(Error::InvalidVaultFormat("Header too short".into()));
        }
        
        // Verify magic number
        if &data[0..8] != VAULT_MAGIC {
            return Err(Error::InvalidVaultFormat("Invalid magic number".into()));
        }
        
        // Parse version
        let version = u16::from_le_bytes([data[8], data[9]]);
        if version > VAULT_VERSION {
            return Err(Error::InvalidVaultFormat(
                format!("Unsupported version: {}", version)
            ));
        }
        
        // Parse flags
        let flags = VaultFlags::from_bits(u16::from_le_bytes([data[10], data[11]]));
        
        // Parse salt
        let mut salt = [0u8; SALT_SIZE];
        salt.copy_from_slice(&data[16..48]);
        
        // Parse counter
        let counter = u64::from_le_bytes([
            data[48], data[49], data[50], data[51],
            data[52], data[53], data[54], data[55],
        ]);
        
        // Parse signature (reserved in v1)
        let mut signature = [0u8; SIGNATURE_SIZE];
        signature.copy_from_slice(&data[56..120]);
        
        // Parse extension info
        let ext_offset = u64::from_le_bytes([
            data[120], data[121], data[122], data[123],
            data[124], data[125], data[126], data[127],
        ]);
        
        let ext_length = u64::from_le_bytes([
            data[128], data[129], data[130], data[131],
            data[132], data[133], data[134], data[135],
        ]);
        
        Ok(Self {
            version,
            flags,
            salt,
            counter,
            signature,
            ext_offset,
            ext_length,
        })
    }
    
    /// Serialize header to bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::MIN_SIZE);
        
        // Magic number
        bytes.extend_from_slice(VAULT_MAGIC);
        
        // Version
        bytes.extend_from_slice(&self.version.to_le_bytes());
        
        // Flags
        bytes.extend_from_slice(&self.flags.bits().to_le_bytes());
        
        // Header size
        bytes.extend_from_slice(&(Self::MIN_SIZE as u32).to_le_bytes());
        
        // Salt
        bytes.extend_from_slice(&self.salt);
        
        // Counter
        bytes.extend_from_slice(&self.counter.to_le_bytes());
        
        // Signature (reserved)
        bytes.extend_from_slice(&self.signature);
        
        // Extension info
        bytes.extend_from_slice(&self.ext_offset.to_le_bytes());
        bytes.extend_from_slice(&self.ext_length.to_le_bytes());
        
        // Pad to minimum size
        bytes.resize(Self::MIN_SIZE, 0);
        
        bytes
    }
    
    /// Increment the monotonic counter
    pub fn increment_counter(&mut self) {
        self.counter = self.counter.saturating_add(1);
    }
}

/// Vault container managing encrypted data
pub struct Vault {
    /// Vault header
    pub header: VaultHeader,
    
    /// File path (if opened from disk)
    pub path: Option<std::path::PathBuf>,
}

impl Vault {
    /// Create a new vault with the given flags
    pub fn new(flags: VaultFlags) -> Result<Self> {
        let header = VaultHeader::new(flags)?;
        
        Ok(Self {
            header,
            path: None,
        })
    }
    
    /// Open an existing vault from a file
    pub fn open<P: AsRef<std::path::Path>>(path: P) -> Result<Self> {
        let data = std::fs::read(&path)
            .map_err(|e| Error::Io(e))?;
        
        let header = VaultHeader::from_bytes(&data)?;
        
        Ok(Self {
            header,
            path: Some(path.as_ref().to_path_buf()),
        })
    }
    
    /// Save vault to a file
    pub fn save<P: AsRef<std::path::Path>>(&mut self, path: P) -> Result<()> {
        let header_bytes = self.header.to_bytes();
        
        std::fs::write(&path, header_bytes)
            .map_err(|e| Error::Io(e))?;
        
        self.path = Some(path.as_ref().to_path_buf());
        
        Ok(())
    }
    
    /// Check if duress mode is enabled
    pub fn has_duress_mode(&self) -> bool {
        self.header.flags.contains(VaultFlags::DURESS_ENABLED)
    }
    
    /// Get the salt for key derivation
    pub fn salt(&self) -> &[u8; SALT_SIZE] {
        &self.header.salt
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_vault_flags() {
        let mut flags = VaultFlags::NONE;
        assert!(!flags.contains(VaultFlags::DURESS_ENABLED));
        
        flags.set(VaultFlags::DURESS_ENABLED);
        assert!(flags.contains(VaultFlags::DURESS_ENABLED));
        
        flags.clear(VaultFlags::DURESS_ENABLED);
        assert!(!flags.contains(VaultFlags::DURESS_ENABLED));
    }
    
    #[test]
    fn test_vault_header_roundtrip() {
        let header = VaultHeader::new(VaultFlags::NONE).unwrap();
        let bytes = header.to_bytes();
        let parsed = VaultHeader::from_bytes(&bytes).unwrap();
        
        assert_eq!(parsed.version, header.version);
        assert_eq!(parsed.flags.bits(), header.flags.bits());
        assert_eq!(parsed.salt, header.salt);
        assert_eq!(parsed.counter, header.counter);
    }
    
    #[test]
    fn test_vault_magic_validation() {
        let mut bytes = vec![0u8; VaultHeader::MIN_SIZE];
        bytes[0..8].copy_from_slice(b"INVALID\0");
        
        let result = VaultHeader::from_bytes(&bytes);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_vault_creation() {
        let vault = Vault::new(VaultFlags::DURESS_ENABLED).unwrap();
        assert!(vault.has_duress_mode());
        assert_eq!(vault.header.version, VAULT_VERSION);
    }
    
    #[test]
    fn test_counter_increment() {
        let mut header = VaultHeader::new(VaultFlags::NONE).unwrap();
        assert_eq!(header.counter, 0);
        
        header.increment_counter();
        assert_eq!(header.counter, 1);
        
        header.increment_counter();
        assert_eq!(header.counter, 2);
    }
}
