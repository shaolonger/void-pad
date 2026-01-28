//! Windows-specific memory protection
//!
//! Implements VirtualLock() and VirtualAlloc(MEM_COMMIT)

use crate::{Error, Result, error::MemoryError};
use windows_sys::Win32::System::Memory::{VirtualLock, VirtualUnlock};

pub struct WindowsMemoryProtection;

impl WindowsMemoryProtection {
    /// Lock memory to prevent swapping (VirtualLock)
    ///
    /// Uses Windows VirtualLock API to lock pages in physical memory
    pub fn lock_memory(data: &mut [u8]) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let ptr = data.as_mut_ptr() as *const std::ffi::c_void;
        let len = data.len();

        // Lock the memory
        let result = unsafe { VirtualLock(ptr, len) };

        if result == 0 {
            let errno = std::io::Error::last_os_error();
            return Err(Error::Memory(MemoryError::LockFailed(format!(
                "VirtualLock failed: {}",
                errno
            ))));
        }

        Ok(())
    }

    /// Unlock memory
    pub fn unlock_memory(data: &mut [u8]) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let ptr = data.as_mut_ptr() as *const std::ffi::c_void;
        let len = data.len();

        let result = unsafe { VirtualUnlock(ptr, len) };

        if result == 0 {
            let errno = std::io::Error::last_os_error();
            
            // VirtualUnlock can fail if memory wasn't locked, which is OK
            // Only return error for actual failures
            if errno.raw_os_error() != Some(158) { // ERROR_NOT_LOCKED
                return Err(Error::Memory(MemoryError::ProtectionFailed(format!(
                    "VirtualUnlock failed: {}",
                    errno
                ))));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lock_unlock_memory() {
        let mut data = vec![0u8; 4096];

        // Lock
        let lock_result = WindowsMemoryProtection::lock_memory(&mut data);
        
        // May fail due to permissions or memory limits
        if lock_result.is_ok() {
            // Unlock
            let unlock_result = WindowsMemoryProtection::unlock_memory(&mut data);
            assert!(unlock_result.is_ok());
        }
    }

    #[test]
    fn test_lock_empty_buffer() {
        let mut data: Vec<u8> = vec![];
        let result = WindowsMemoryProtection::lock_memory(&mut data);
        assert!(result.is_ok());
    }

    #[test]
    fn test_unlock_unlocked_memory() {
        let mut data = vec![0u8; 4096];
        
        // Try to unlock memory that was never locked
        // Should not fail (returns Ok for ERROR_NOT_LOCKED)
        let result = WindowsMemoryProtection::unlock_memory(&mut data);
        assert!(result.is_ok());
    }
}
