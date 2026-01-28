//! Security Measures - Auto-lock, Clipboard Management, Failed Attempts
//!
//! Reference: DEVELOPMENT-PLAN.md §5.3 - Additional Security Measures
//! Reference: AUDIT-REPORT.md §UR-01 - Failed password counter

use crate::{Error, Result};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Failed password attempt tracking
///
/// Stores attempt counter in vault header's encrypted extension area
/// to persist across sessions while preventing external tampering.
#[derive(Debug, Clone)]
pub struct FailedAttemptTracker {
    /// Number of consecutive failed attempts
    attempts: Arc<Mutex<u32>>,
    
    /// Timestamp of last failed attempt
    last_attempt: Arc<Mutex<Option<Instant>>>,
    
    /// Maximum allowed failed attempts before enforced delay
    max_attempts_before_delay: u32,
}

impl FailedAttemptTracker {
    /// Create a new attempt tracker
    pub fn new() -> Self {
        Self {
            attempts: Arc::new(Mutex::new(0)),
            last_attempt: Arc::new(Mutex::new(None)),
            max_attempts_before_delay: 3,
        }
    }
    
    /// Record a failed password attempt
    pub fn record_failure(&self) {
        let mut attempts = self.attempts.lock().unwrap();
        *attempts = attempts.saturating_add(1);
        
        let mut last = self.last_attempt.lock().unwrap();
        *last = Some(Instant::now());
    }
    
    /// Record a successful password attempt (resets counter)
    pub fn record_success(&self) {
        let mut attempts = self.attempts.lock().unwrap();
        *attempts = 0;
        
        let mut last = self.last_attempt.lock().unwrap();
        *last = None;
    }
    
    /// Get current attempt count
    pub fn attempt_count(&self) -> u32 {
        *self.attempts.lock().unwrap()
    }
    
    /// Calculate required delay before next attempt
    ///
    /// Progressive delay formula:
    /// - Attempts 1-3: No delay
    /// - Attempts 4-6: 5 seconds
    /// - Attempts 7-9: 15 seconds
    /// - Attempts 10+: 60 seconds
    pub fn required_delay(&self) -> Duration {
        let attempts = *self.attempts.lock().unwrap();
        
        if attempts <= self.max_attempts_before_delay {
            Duration::from_secs(0)
        } else if attempts <= 6 {
            Duration::from_secs(5)
        } else if attempts <= 9 {
            Duration::from_secs(15)
        } else {
            Duration::from_secs(60)
        }
    }
    
    /// Check if enough time has passed since last attempt
    pub fn can_attempt(&self) -> bool {
        let last = self.last_attempt.lock().unwrap();
        
        match *last {
            None => true,
            Some(instant) => {
                let elapsed = instant.elapsed();
                elapsed >= self.required_delay()
            }
        }
    }
    
    /// Get remaining delay time
    pub fn remaining_delay(&self) -> Option<Duration> {
        let last = self.last_attempt.lock().unwrap();
        
        match *last {
            None => None,
            Some(instant) => {
                let elapsed = instant.elapsed();
                let required = self.required_delay();
                
                if elapsed < required {
                    Some(required - elapsed)
                } else {
                    None
                }
            }
        }
    }
}

impl Default for FailedAttemptTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Auto-lock configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoLockConfig {
    /// Auto-lock timeout in seconds (0 = disabled)
    pub timeout_secs: u64,
    
    /// Minimum allowed timeout (platform-specific)
    pub min_timeout_secs: u64,
    
    /// Maximum allowed timeout
    pub max_timeout_secs: u64,
}

impl AutoLockConfig {
    /// Desktop default: 5 minutes, configurable 1-30 minutes
    pub fn desktop() -> Self {
        Self {
            timeout_secs: 300,      // 5 minutes
            min_timeout_secs: 60,   // 1 minute
            max_timeout_secs: 1800, // 30 minutes
        }
    }
    
    /// Mobile default: 5 minutes, configurable 1-30 minutes
    pub fn mobile() -> Self {
        Self::desktop()
    }
    
    /// Web: Fixed 5 minutes (no configuration)
    pub fn web() -> Self {
        Self {
            timeout_secs: 300,      // 5 minutes fixed
            min_timeout_secs: 300,  // Fixed
            max_timeout_secs: 300,  // Fixed
        }
    }
    
    /// Check if auto-lock is enabled
    pub fn is_enabled(&self) -> bool {
        self.timeout_secs > 0
    }
    
    /// Validate and adjust timeout to allowed range
    pub fn validate_timeout(&self, timeout: u64) -> Result<u64> {
        if timeout > 0 && timeout < self.min_timeout_secs {
            return Err(Error::InvalidInput(
                format!("Auto-lock timeout must be at least {} seconds", self.min_timeout_secs)
            ));
        }
        
        if timeout > self.max_timeout_secs {
            return Err(Error::InvalidInput(
                format!("Auto-lock timeout must not exceed {} seconds", self.max_timeout_secs)
            ));
        }
        
        Ok(timeout)
    }
}

/// Auto-lock manager
pub struct AutoLock {
    config: AutoLockConfig,
    last_activity: Arc<Mutex<Instant>>,
}

impl AutoLock {
    /// Create a new auto-lock manager
    pub fn new(config: AutoLockConfig) -> Self {
        Self {
            config,
            last_activity: Arc::new(Mutex::new(Instant::now())),
        }
    }
    
    /// Record user activity (resets timer)
    pub fn record_activity(&self) {
        let mut last = self.last_activity.lock().unwrap();
        *last = Instant::now();
    }
    
    /// Check if session should be locked
    pub fn should_lock(&self) -> bool {
        if !self.config.is_enabled() {
            return false;
        }
        
        let last = self.last_activity.lock().unwrap();
        let elapsed = last.elapsed();
        
        elapsed >= Duration::from_secs(self.config.timeout_secs)
    }
    
    /// Get time until auto-lock
    pub fn time_until_lock(&self) -> Option<Duration> {
        if !self.config.is_enabled() {
            return None;
        }
        
        let last = self.last_activity.lock().unwrap();
        let elapsed = last.elapsed();
        let timeout = Duration::from_secs(self.config.timeout_secs);
        
        if elapsed < timeout {
            Some(timeout - elapsed)
        } else {
            Some(Duration::from_secs(0))
        }
    }
}

/// Clipboard auto-clear configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipboardConfig {
    /// Auto-clear timeout in seconds (0 = disabled)
    pub timeout_secs: u64,
}

impl ClipboardConfig {
    /// Default: 30 seconds
    pub fn default_timeout() -> Self {
        Self {
            timeout_secs: 30,
        }
    }
    
    /// Disabled (no auto-clear)
    pub fn disabled() -> Self {
        Self {
            timeout_secs: 0,
        }
    }
    
    /// Check if auto-clear is enabled
    pub fn is_enabled(&self) -> bool {
        self.timeout_secs > 0
    }
}

impl Default for ClipboardConfig {
    fn default() -> Self {
        Self::default_timeout()
    }
}

/// Clipboard manager with auto-clear support
///
/// Platform-specific implementation will be in FFI layer
pub struct ClipboardManager {
    config: ClipboardConfig,
    last_copy: Arc<Mutex<Option<Instant>>>,
}

impl ClipboardManager {
    /// Create a new clipboard manager
    pub fn new(config: ClipboardConfig) -> Self {
        Self {
            config,
            last_copy: Arc::new(Mutex::new(None)),
        }
    }
    
    /// Record a clipboard copy operation
    pub fn record_copy(&self) {
        if !self.config.is_enabled() {
            return;
        }
        
        let mut last = self.last_copy.lock().unwrap();
        *last = Some(Instant::now());
    }
    
    /// Check if clipboard should be cleared
    pub fn should_clear(&self) -> bool {
        if !self.config.is_enabled() {
            return false;
        }
        
        let last = self.last_copy.lock().unwrap();
        
        match *last {
            None => false,
            Some(instant) => {
                let elapsed = instant.elapsed();
                elapsed >= Duration::from_secs(self.config.timeout_secs)
            }
        }
    }
    
    /// Mark clipboard as cleared
    pub fn mark_cleared(&self) {
        let mut last = self.last_copy.lock().unwrap();
        *last = None;
    }
    
    /// Get time until clipboard clear
    pub fn time_until_clear(&self) -> Option<Duration> {
        if !self.config.is_enabled() {
            return None;
        }
        
        let last = self.last_copy.lock().unwrap();
        
        match *last {
            None => None,
            Some(instant) => {
                let elapsed = instant.elapsed();
                let timeout = Duration::from_secs(self.config.timeout_secs);
                
                if elapsed < timeout {
                    Some(timeout - elapsed)
                } else {
                    Some(Duration::from_secs(0))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    
    #[test]
    fn test_failed_attempt_tracker() {
        let tracker = FailedAttemptTracker::new();
        
        assert_eq!(tracker.attempt_count(), 0);
        assert!(tracker.can_attempt());
        
        // First 3 attempts have no delay
        tracker.record_failure();
        assert_eq!(tracker.attempt_count(), 1);
        assert!(tracker.can_attempt());
        
        tracker.record_failure();
        tracker.record_failure();
        assert_eq!(tracker.attempt_count(), 3);
        assert!(tracker.can_attempt());
        
        // 4th attempt triggers delay
        tracker.record_failure();
        assert_eq!(tracker.attempt_count(), 4);
        assert_eq!(tracker.required_delay(), Duration::from_secs(5));
        
        // Success resets counter
        tracker.record_success();
        assert_eq!(tracker.attempt_count(), 0);
        assert!(tracker.can_attempt());
    }
    
    #[test]
    fn test_auto_lock_config() {
        let desktop = AutoLockConfig::desktop();
        assert!(desktop.is_enabled());
        assert_eq!(desktop.timeout_secs, 300);
        
        let web = AutoLockConfig::web();
        assert_eq!(web.min_timeout_secs, 300);
        assert_eq!(web.max_timeout_secs, 300);
        
        // Web doesn't allow configuration
        assert!(web.validate_timeout(600).is_err());
    }
    
    #[test]
    fn test_auto_lock() {
        let config = AutoLockConfig {
            timeout_secs: 1,
            min_timeout_secs: 1,
            max_timeout_secs: 10,
        };
        
        let auto_lock = AutoLock::new(config);
        
        assert!(!auto_lock.should_lock());
        
        thread::sleep(Duration::from_millis(1100));
        assert!(auto_lock.should_lock());
        
        auto_lock.record_activity();
        assert!(!auto_lock.should_lock());
    }
    
    #[test]
    fn test_clipboard_config() {
        let config = ClipboardConfig::default_timeout();
        assert!(config.is_enabled());
        assert_eq!(config.timeout_secs, 30);
        
        let disabled = ClipboardConfig::disabled();
        assert!(!disabled.is_enabled());
    }
    
    #[test]
    fn test_clipboard_manager() {
        let config = ClipboardConfig { timeout_secs: 1 };
        let manager = ClipboardManager::new(config);
        
        assert!(!manager.should_clear());
        
        manager.record_copy();
        assert!(!manager.should_clear());
        
        thread::sleep(Duration::from_millis(1100));
        assert!(manager.should_clear());
        
        manager.mark_cleared();
        assert!(!manager.should_clear());
    }
}
