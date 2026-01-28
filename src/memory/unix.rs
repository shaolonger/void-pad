//! Unix-specific memory protection
//!
//! Implements mlock() + MADV_DONTDUMP for Linux and macOS

use crate::{Error, Result, error::MemoryError};

pub struct UnixMemoryProtection;

impl UnixMemoryProtection {
    /// Lock memory to prevent swapping (mlock)
    ///
    /// Also attempts to disable core dumps for this memory region
    pub fn lock_memory(data: &mut [u8]) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let ptr = data.as_mut_ptr() as *mut libc::c_void;
        let len = data.len();

        // Lock the memory
        let mlock_result = unsafe { libc::mlock(ptr, len) };

        if mlock_result != 0 {
            let errno = std::io::Error::last_os_error();
            return Err(Error::Memory(MemoryError::LockFailed(format!(
                "mlock failed: {}",
                errno
            ))));
        }

        // Try to prevent core dumps (Linux-specific)
        #[cfg(target_os = "linux")]
        {
            let madvise_result = unsafe {
                libc::madvise(ptr, len, libc::MADV_DONTDUMP)
            };

            if madvise_result != 0 {
                // Non-fatal: warn but don't fail
                eprintln!(
                    "Warning: madvise(MADV_DONTDUMP) failed: {}",
                    std::io::Error::last_os_error()
                );
            }
        }

        Ok(())
    }

    /// Unlock memory
    pub fn unlock_memory(data: &mut [u8]) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let ptr = data.as_mut_ptr() as *mut libc::c_void;
        let len = data.len();

        let result = unsafe { libc::munlock(ptr, len) };

        if result != 0 {
            let errno = std::io::Error::last_os_error();
            return Err(Error::Memory(MemoryError::ProtectionFailed(format!(
                "munlock failed: {}",
                errno
            ))));
        }

        Ok(())
    }

    /// Disable core dumps for the entire process (best effort)
    #[allow(dead_code)]
    pub fn disable_core_dumps() -> Result<()> {
        let rlimit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };

        let result = unsafe {
            libc::setrlimit(libc::RLIMIT_CORE, &rlimit as *const libc::rlimit)
        };

        if result != 0 {
            let errno = std::io::Error::last_os_error();
            eprintln!("Warning: Failed to disable core dumps: {}", errno);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lock_unlock_memory() {
        let mut data = vec![0u8; 4096]; // Use page-aligned size

        // Lock
        let lock_result = UnixMemoryProtection::lock_memory(&mut data);
        
        // May fail due to permissions, so we just check it doesn't panic
        if lock_result.is_ok() {
            // Unlock
            let unlock_result = UnixMemoryProtection::unlock_memory(&mut data);
            assert!(unlock_result.is_ok());
        }
    }

    #[test]
    fn test_lock_empty_buffer() {
        let mut data: Vec<u8> = vec![];
        let result = UnixMemoryProtection::lock_memory(&mut data);
        assert!(result.is_ok());
    }
}
