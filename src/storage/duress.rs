//! Duress Mode Implementation
//!
//! Provides plausible deniability through a separate duress password that
//! opens a decoy vault region. The duress region is indistinguishable from
//! padding to external observers.
//!
//! Reference: DEVELOPMENT-PLAN.md §5.1 - Duress Mode
//! Reference: AUDIT-REPORT.md §UR-04 - Duress region sizing

use crate::crypto::kdf::{derive_master_key, Argon2Params};
use crate::crypto::keys::MasterKey;
use crate::{Error, Result};

/// Size of the duress salt (256 bits, separate from main vault salt)
pub const DURESS_SALT_SIZE: usize = 32;

/// Duress region sizing strategy
///
/// The duress region must be:
/// 1. Large enough to be plausible as a real vault
/// 2. Small enough to not waste excessive space
/// 3. Indistinguishable from encrypted padding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuressRegionSize {
    /// Small decoy (1-10 MB) - minimal plausible vault
    Small,
    
    /// Medium decoy (10-50 MB) - typical personal vault
    Medium,
    
    /// Large decoy (50-200 MB) - vault with media content
    Large,
    
    /// Custom size in bytes
    Custom(u64),
}

impl DuressRegionSize {
    /// Get the size in bytes
    pub fn bytes(&self) -> u64 {
        match self {
            Self::Small => 1024 * 1024 * 5,      // 5 MB
            Self::Medium => 1024 * 1024 * 25,     // 25 MB
            Self::Large => 1024 * 1024 * 100,     // 100 MB
            Self::Custom(size) => *size,
        }
    }
    
    /// Validate the duress region size
    pub fn validate(&self) -> Result<()> {
        let bytes = self.bytes();
        
        // Minimum size: 1 MB (enough for a few text entries)
        if bytes < 1024 * 1024 {
            return Err(Error::InvalidInput(
                "Duress region must be at least 1 MB".into()
            ));
        }
        
        // Maximum size: 500 MB (reasonable upper bound)
        if bytes > 500 * 1024 * 1024 {
            return Err(Error::InvalidInput(
                "Duress region must not exceed 500 MB".into()
            ));
        }
        
        Ok(())
    }
}

impl Default for DuressRegionSize {
    fn default() -> Self {
        Self::Medium
    }
}

/// Duress mode configuration
#[derive(Debug, Clone)]
pub struct DuressConfig {
    /// Duress salt (separate from main vault salt)
    pub salt: [u8; DURESS_SALT_SIZE],
    
    /// Size of the duress region
    pub region_size: DuressRegionSize,
    
    /// Argon2 parameters for duress key derivation
    /// (typically same as main vault for indistinguishability)
    pub kdf_params: Argon2Params,
}

impl DuressConfig {
    /// Create a new duress configuration with random salt
    pub fn new(region_size: DuressRegionSize) -> Result<Self> {
        region_size.validate()?;
        
        let mut salt = [0u8; DURESS_SALT_SIZE];
        getrandom::getrandom(&mut salt)
            .map_err(|_| Error::Crypto(crate::error::CryptoError::EncryptionFailed("Failed to generate duress salt".into())))?;
        
        Ok(Self {
            salt,
            region_size,
            kdf_params: Argon2Params::default(),
        })
    }
    
    /// Create duress configuration from existing salt
    pub fn from_salt(salt: [u8; DURESS_SALT_SIZE], region_size: DuressRegionSize) -> Result<Self> {
        region_size.validate()?;
        
        Ok(Self {
            salt,
            region_size,
            kdf_params: Argon2Params::default(),
        })
    }
}

/// Derive duress master key from password
///
/// Uses the same Argon2id parameters as the main vault to ensure
/// the derivation is indistinguishable from normal vault unlock.
pub fn derive_duress_key(
    password: impl AsRef<[u8]>,
    config: &DuressConfig,
) -> Result<MasterKey> {
    let password = password.as_ref().to_vec();
    let key_bytes = derive_master_key(password, &config.salt, &config.kdf_params)?;
    Ok(MasterKey::new(key_bytes))
}

/// Duress region metadata
///
/// Stored in the vault header's encrypted extension area
#[derive(Debug, Clone)]
pub struct DuressRegion {
    /// Offset in the vault file where the duress region starts
    pub offset: u64,
    
    /// Size of the duress region in bytes
    pub size: u64,
    
    /// Duress salt
    pub salt: [u8; DURESS_SALT_SIZE],
}

impl DuressRegion {
    /// Create a new duress region
    pub fn new(offset: u64, size: u64, salt: [u8; DURESS_SALT_SIZE]) -> Self {
        Self { offset, size, salt }
    }
    
    /// Check if an offset falls within this duress region
    pub fn contains(&self, offset: u64) -> bool {
        offset >= self.offset && offset < self.offset + self.size
    }
    
    /// Get the end offset of this region
    pub fn end_offset(&self) -> u64 {
        self.offset + self.size
    }
}

/// Plausible deniability helper
///
/// Ensures duress regions are indistinguishable from encrypted padding
pub mod plausible_deniability {
    use super::*;
    
    /// Fill a buffer with encrypted padding that is indistinguishable
    /// from real encrypted data
    ///
    /// Uses random data encrypted with a random key, making it
    /// computationally indistinguishable from legitimate encrypted content.
    pub fn generate_plausible_padding(size: usize) -> Result<Vec<u8>> {
        // Simply use CSPRNG - XChaCha20-Poly1305 ciphertext is indistinguishable
        // from random data, so we don't need to actually encrypt anything
        let mut padding = vec![0u8; size];
        getrandom::getrandom(&mut padding)
            .map_err(|_| Error::Crypto(crate::error::CryptoError::EncryptionFailed("Failed to generate padding".into())))?;
        Ok(padding)
    }
    
    /// Verify that a region looks like encrypted data
    ///
    /// Returns Ok if the region passes basic statistical tests
    /// (chi-square test for randomness)
    pub fn verify_plausibility(data: &[u8]) -> Result<()> {
        if data.is_empty() {
            return Err(Error::InvalidInput("Empty data for plausibility check".into()));
        }
        
        // Basic chi-square test for byte distribution
        let mut counts = [0u64; 256];
        for &byte in data {
            counts[byte as usize] += 1;
        }
        
        let expected = data.len() as f64 / 256.0;
        let mut chi_square = 0.0;
        
        for &count in &counts {
            let diff = count as f64 - expected;
            chi_square += (diff * diff) / expected;
        }
        
        // Critical value for chi-square with 255 degrees of freedom at 0.01 significance
        // Approximate value: 310.46
        if chi_square > 350.0 {
            return Err(Error::InvalidInput(
                "Data does not appear random (failed plausibility check)".into()
            ));
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_duress_region_size() {
        assert_eq!(DuressRegionSize::Small.bytes(), 5 * 1024 * 1024);
        assert_eq!(DuressRegionSize::Medium.bytes(), 25 * 1024 * 1024);
        assert_eq!(DuressRegionSize::Large.bytes(), 100 * 1024 * 1024);
        
        // Validation
        assert!(DuressRegionSize::Small.validate().is_ok());
        assert!(DuressRegionSize::Medium.validate().is_ok());
        assert!(DuressRegionSize::Large.validate().is_ok());
        
        // Too small
        assert!(DuressRegionSize::Custom(1024).validate().is_err());
        
        // Too large
        assert!(DuressRegionSize::Custom(600 * 1024 * 1024).validate().is_err());
    }
    
    #[test]
    fn test_duress_config_creation() {
        let config = DuressConfig::new(DuressRegionSize::Medium).unwrap();
        assert_eq!(config.salt.len(), DURESS_SALT_SIZE);
        assert_eq!(config.region_size, DuressRegionSize::Medium);
    }
    
    #[test]
    fn test_duress_key_derivation() {
        let config = DuressConfig::new(DuressRegionSize::Small).unwrap();
        let password = b"duress_password_123";
        
        let key1 = derive_duress_key(password, &config).unwrap();
        let key2 = derive_duress_key(password, &config).unwrap();
        
        // Same password and config should produce the same key
        assert_eq!(key1.expose_secret(), key2.expose_secret());
    }
    
    #[test]
    fn test_duress_region() {
        let salt = [42u8; DURESS_SALT_SIZE];
        let region = DuressRegion::new(1000, 5000, salt);
        
        assert!(region.contains(1000));
        assert!(region.contains(3000));
        assert!(region.contains(5999));
        assert!(!region.contains(999));
        assert!(!region.contains(6000));
        assert_eq!(region.end_offset(), 6000);
    }
    
    #[test]
    fn test_plausible_padding() {
        let padding = plausible_deniability::generate_plausible_padding(1024).unwrap();
        assert_eq!(padding.len(), 1024);
        
        // Should pass plausibility check
        assert!(plausible_deniability::verify_plausibility(&padding).is_ok());
    }
    
    #[test]
    fn test_plausibility_check() {
        // Random data should pass
        let random: Vec<u8> = (0..1000).map(|_| rand::random()).collect();
        assert!(plausible_deniability::verify_plausibility(&random).is_ok());
        
        // Non-random data should fail
        let non_random = vec![0u8; 1000];
        assert!(plausible_deniability::verify_plausibility(&non_random).is_err());
    }
}
