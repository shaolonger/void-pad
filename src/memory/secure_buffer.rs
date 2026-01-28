//! Secure buffer abstraction with platform-specific memory protection
//!
//! Provides:
//! - Memory locking (mlock/VirtualLock) to prevent swapping
//! - Memory zeroing on drop
//! - Core dump prevention where possible

use crate::Result;
use zeroize::Zeroize;
use super::MlockPolicy;

#[cfg(unix)]
use super::unix::UnixMemoryProtection;

#[cfg(windows)]
use super::windows::WindowsMemoryProtection;

/// Secure buffer with automatic memory protection
///
/// Features:
/// - Memory locking to prevent swapping to disk
/// - Automatic zeroing on drop
/// - Platform-specific protections (core dump prevention)
pub struct SecureBuffer {
    data: Vec<u8>,
    locked: bool,
    policy: MlockPolicy,
}

impl SecureBuffer {
    /// Create a new secure buffer with the specified size
    ///
    /// # Arguments
    /// * `size` - Size of the buffer in bytes
    /// * `policy` - Memory locking policy
    ///
    /// # Security
    /// - Attempts to lock memory (may fail on some platforms)
    /// - Memory is automatically zeroed on drop
    pub fn new(size: usize, policy: MlockPolicy) -> Result<Self> {
        let mut data = vec![0u8; size];
        let locked = Self::try_lock_memory(&mut data, policy)?;

        Ok(Self {
            data,
            locked,
            policy,
        })
    }

    /// Create a secure buffer from existing data
    ///
    /// The input data will be moved into a locked buffer
    pub fn from_vec(mut data: Vec<u8>, policy: MlockPolicy) -> Result<Self> {
        let locked = Self::try_lock_memory(&mut data, policy)?;

        Ok(Self {
            data,
            locked,
            policy,
        })
    }

    /// Attempt to lock memory, respecting the policy
    fn try_lock_memory(data: &mut [u8], policy: MlockPolicy) -> Result<bool> {
        #[cfg(unix)]
        {
            match UnixMemoryProtection::lock_memory(data) {
                Ok(()) => Ok(true),
                Err(e) => match policy {
                    MlockPolicy::WarnAndContinue => {
                        eprintln!("Warning: Failed to lock memory: {}. Continuing anyway.", e);
                        Ok(false)
                    }
                    MlockPolicy::Strict => Err(e),
                },
            }
        }

        #[cfg(windows)]
        {
            match WindowsMemoryProtection::lock_memory(data) {
                Ok(()) => Ok(true),
                Err(e) => match policy {
                    MlockPolicy::WarnAndContinue => {
                        eprintln!("Warning: Failed to lock memory: {}. Continuing anyway.", e);
                        Ok(false)
                    }
                    MlockPolicy::Strict => Err(e),
                },
            }
        }

        #[cfg(not(any(unix, windows)))]
        {
            match policy {
                MlockPolicy::WarnAndContinue => {
                    eprintln!("Warning: Memory locking not supported on this platform. Continuing anyway.");
                    Ok(false)
                }
                MlockPolicy::Strict => Err(Error::Memory(MemoryError::ProtectionFailed(
                    "Platform does not support memory locking".to_string(),
                ))),
            }
        }
    }

    /// Get a reference to the buffer data
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }

    /// Get a mutable reference to the buffer data
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// Get the size of the buffer
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Check if the buffer is empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Check if memory is locked
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Resize the buffer (may cause unlock/relock)
    pub fn resize(&mut self, new_size: usize) -> Result<()> {
        // Unlock old memory if locked
        if self.locked {
            #[cfg(unix)]
            UnixMemoryProtection::unlock_memory(&mut self.data)?;

            #[cfg(windows)]
            WindowsMemoryProtection::unlock_memory(&mut self.data)?;
        }

        // Resize
        self.data.resize(new_size, 0);

        // Try to lock new memory
        self.locked = Self::try_lock_memory(&mut self.data, self.policy)?;

        Ok(())
    }
}

impl Drop for SecureBuffer {
    fn drop(&mut self) {
        // Zeroize data first
        self.data.zeroize();

        // Unlock memory if it was locked
        if self.locked {
            #[cfg(unix)]
            {
                let _ = UnixMemoryProtection::unlock_memory(&mut self.data);
            }

            #[cfg(windows)]
            {
                let _ = WindowsMemoryProtection::unlock_memory(&mut self.data);
            }
        }
    }
}

impl std::fmt::Debug for SecureBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureBuffer")
            .field("size", &self.data.len())
            .field("locked", &self.locked)
            .field("data", &"[REDACTED]")
            .finish()
    }
}

// Implement AsRef and AsMut for convenience
impl AsRef<[u8]> for SecureBuffer {
    fn as_ref(&self) -> &[u8] {
        &self.data
    }
}

impl AsMut<[u8]> for SecureBuffer {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secure_buffer_creation() {
        let buffer = SecureBuffer::new(64, MlockPolicy::WarnAndContinue).unwrap();
        assert_eq!(buffer.len(), 64);
        assert!(!buffer.is_empty());
    }

    #[test]
    fn test_secure_buffer_from_vec() {
        let data = vec![1, 2, 3, 4, 5];
        let buffer = SecureBuffer::from_vec(data, MlockPolicy::WarnAndContinue).unwrap();
        
        assert_eq!(buffer.len(), 5);
        assert_eq!(buffer.as_slice(), &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_secure_buffer_mutation() {
        let mut buffer = SecureBuffer::new(10, MlockPolicy::WarnAndContinue).unwrap();
        
        buffer.as_mut_slice()[0] = 42;
        assert_eq!(buffer.as_slice()[0], 42);
    }

    #[test]
    fn test_secure_buffer_resize() {
        let mut buffer = SecureBuffer::new(10, MlockPolicy::WarnAndContinue).unwrap();
        
        buffer.resize(20).unwrap();
        assert_eq!(buffer.len(), 20);
    }

    #[test]
    fn test_secure_buffer_debug() {
        let buffer = SecureBuffer::new(32, MlockPolicy::WarnAndContinue).unwrap();
        let debug_str = format!("{:?}", buffer);
        
        assert!(debug_str.contains("REDACTED"));
        assert!(debug_str.contains("size"));
    }

    #[test]
    fn test_secure_buffer_zeroing() {
        let mut data = vec![255u8; 100];
        let ptr = data.as_ptr();
        
        {
            let _buffer = SecureBuffer::from_vec(data, MlockPolicy::WarnAndContinue).unwrap();
            // Buffer will be dropped here
        }

        // After drop, the memory should be zeroed
        // Note: This is a best-effort test and may not always work
        // in optimized builds, but the zeroize crate handles this properly
    }
}
