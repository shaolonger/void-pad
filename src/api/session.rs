//! Session Management
//!
//! Manages vault lifecycle and lock/unlock state.
//! Reference: DEVELOPMENT-PLAN.md Phase 3.1 - Session Management

use super::error::{ApiError, ApiResult};
use super::validation::{validate_password, validate_vault_path};
use super::security::{FailedAttemptTracker, AutoLock, AutoLockConfig};
use crate::crypto::keys::MasterKey;
use crate::crypto::kdf::{derive_master_key as derive_key, Argon2Params};
use crate::storage::vault::Vault;
use crate::storage::entry::EntryManager;
use crate::storage::catalog::{Catalog, EntryType};
use crate::storage::EntryOperations;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use uuid::Uuid;

/// Helper function to derive master key from password and salt
fn derive_master_key_from_password(password: &[u8], salt: &[u8]) -> crate::Result<MasterKey> {
    // Use default desktop parameters for now
    let params = Argon2Params::default();
    let key_bytes = derive_key(password.to_vec(), salt, &params)?;
    Ok(MasterKey::new(key_bytes))
}

/// Session state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    /// No vault loaded
    Idle,

    /// Vault loaded but locked (no master key)
    Locked,

    /// Vault unlocked (master key available)
    Unlocked,
}

/// Session configuration
#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// Auto-lock timeout in seconds (0 = disabled)
    pub auto_lock_timeout: u64,

    /// Enable duress mode
    pub duress_mode_enabled: bool,

    /// Platform type (for validation)
    pub platform: super::validation::Platform,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            auto_lock_timeout: 300, // 5 minutes default
            duress_mode_enabled: false,
            platform: super::validation::Platform::Desktop,
        }
    }
}

/// Session manager for vault operations
///
/// Thread-safe session management with lock/unlock state tracking.
pub struct Session {
    state: Arc<RwLock<SessionStateInner>>,
    config: SessionConfig,
    failed_attempts: FailedAttemptTracker,
    auto_lock: AutoLock,
}

struct SessionStateInner {
    state: SessionState,
    vault: Option<Vault>,
    master_key: Option<MasterKey>,
    vault_path: Option<PathBuf>,
    last_activity: Instant,
    entry_manager: Option<EntryManager>,
}

impl Session {
    /// Create a new session with default config
    pub fn new() -> Self {
        Self::with_config(SessionConfig::default())
    }

    /// Create a new session with custom config
    pub fn with_config(config: SessionConfig) -> Self {
        let auto_lock_config = match config.platform {
            super::validation::Platform::Desktop => {
                let mut cfg = AutoLockConfig::desktop();
                cfg.timeout_secs = config.auto_lock_timeout;
                cfg
            },
            super::validation::Platform::Mobile => {
                let mut cfg = AutoLockConfig::mobile();
                cfg.timeout_secs = config.auto_lock_timeout;
                cfg
            },
            super::validation::Platform::Web => AutoLockConfig::web(),
        };
        
        Self {
            state: Arc::new(RwLock::new(SessionStateInner {
                state: SessionState::Idle,
                vault: None,
                master_key: None,
                vault_path: None,
                last_activity: Instant::now(),
                entry_manager: None,
            })),
            config,
            failed_attempts: FailedAttemptTracker::new(),
            auto_lock: AutoLock::new(auto_lock_config),
        }
    }

    /// Get current session state
    pub fn state(&self) -> SessionState {
        self.state.read().unwrap().state
    }
    
    /// Check if session should auto-lock and lock if needed
    pub fn check_auto_lock(&self) -> ApiResult<bool> {
        if self.auto_lock.should_lock() {
            self.lock_vault()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    
    /// Get failed attempt count
    pub fn failed_attempt_count(&self) -> u32 {
        self.failed_attempts.attempt_count()
    }
    
    /// Get remaining delay before next password attempt
    pub fn remaining_password_delay(&self) -> Option<Duration> {
        self.failed_attempts.remaining_delay()
    }

    /// Create a new vault
    pub fn create_vault(&self, path: &str, password: &str) -> ApiResult<()> {
        validate_vault_path(path)?;
        validate_password(password)?;

        let mut inner = self.state.write().unwrap();

        if inner.state != SessionState::Idle {
            return Err(ApiError::VaultAlreadyUnlocked);
        }

        // Create new vault
        let flags = crate::storage::vault::VaultFlags::NONE;
        let vault = Vault::new(flags).map_err(ApiError::from)?;

        // Derive master key from password
        let salt = vault.salt();
        let master_key = derive_master_key_from_password(password.as_bytes(), salt)
            .map_err(ApiError::from)?;

        // Initialize entry manager with empty catalog
        let catalog = Catalog::new();
        let content_key = *master_key.expose_secret();
        let entry_manager = EntryManager::new(catalog, content_key);
        
        inner.vault = Some(vault);
        inner.master_key = Some(master_key);
        inner.entry_manager = Some(entry_manager);
        inner.vault_path = Some(PathBuf::from(path));
        inner.state = SessionState::Unlocked;
        inner.last_activity = Instant::now();

        Ok(())
    }

    /// Open an existing vault (loads but remains locked)
    pub fn open_vault(&self, path: &str) -> ApiResult<()> {
        validate_vault_path(path)?;

        let mut inner = self.state.write().unwrap();

        if inner.state != SessionState::Idle {
            return Err(ApiError::VaultAlreadyUnlocked);
        }

        // Load vault from disk
        let vault = Vault::open(path).map_err(ApiError::from)?;

        inner.vault = Some(vault);
        inner.vault_path = Some(PathBuf::from(path));
        inner.state = SessionState::Locked;
        inner.last_activity = Instant::now();

        Ok(())
    }

    /// Unlock the vault with password
    pub fn unlock(&self, password: &str) -> ApiResult<()> {
        validate_password(password)?;

        // Check if we need to wait due to failed attempts
        if !self.failed_attempts.can_attempt() {
            return Err(ApiError::TooManyFailedAttempts);
        }

        let mut inner = self.state.write().unwrap();

        if inner.state == SessionState::Idle {
            return Err(ApiError::VaultNotFound);
        }

        if inner.state == SessionState::Unlocked {
            return Err(ApiError::VaultAlreadyUnlocked);
        }

        let vault = inner.vault.as_ref().ok_or(ApiError::InternalError)?;
        let salt = vault.salt();

        // Derive master key and verify
        let master_key = derive_master_key_from_password(password.as_bytes(), salt)
            .map_err(|e| {
                // Record failed attempt on crypto error
                self.failed_attempts.record_failure();
                ApiError::from(e)
            })?;

        // TODO: Add actual password verification once catalog decryption is implemented
        // For now, we'll store the key and verify on first use

        // Initialize entry manager with empty catalog (TODO: load from vault file)
        let catalog = Catalog::new();
        let content_key = *master_key.expose_secret();
        let entry_manager = EntryManager::new(catalog, content_key);
        
        inner.master_key = Some(master_key);
        inner.entry_manager = Some(entry_manager);
        inner.state = SessionState::Unlocked;
        inner.last_activity = Instant::now();
        
        // Record successful unlock
        self.failed_attempts.record_success();
        self.auto_lock.record_activity();

        Ok(())
    }

    /// Lock the vault (clears master key from memory)
    pub fn lock(&self) -> ApiResult<()> {
        self.lock_vault()
    }
    
    /// Internal lock method
    fn lock_vault(&self) -> ApiResult<()> {
        let mut inner = self.state.write().unwrap();

        if inner.state != SessionState::Unlocked {
            return Err(ApiError::VaultLocked);
        }

        // Clear master key and entry manager (zeroize will happen on drop)
        inner.master_key = None;
        inner.entry_manager = None;
        inner.state = SessionState::Locked;
        inner.last_activity = Instant::now();

        Ok(())
    }

    /// Close the vault (saves and clears everything)
    pub fn close(&self) -> ApiResult<()> {
        let mut inner = self.state.write().unwrap();

        if inner.state == SessionState::Idle {
            return Ok(());
        }

        // Save vault if unlocked and path exists
        let should_save = inner.state == SessionState::Unlocked && inner.vault.is_some() && inner.vault_path.is_some();
        if should_save {
            let path = inner.vault_path.clone().unwrap();
            let vault = inner.vault.as_mut().unwrap();
            vault.save(&path).map_err(ApiError::from)?;
        }

        // Clear everything
        inner.vault = None;
        inner.master_key = None;
        inner.entry_manager = None;
        inner.vault_path = None;
        inner.state = SessionState::Idle;
        inner.last_activity = Instant::now();

        Ok(())
    }

    /// Update last activity timestamp (call on any user interaction)
    pub fn update_activity(&self) {
        let mut inner = self.state.write().unwrap();
        inner.last_activity = Instant::now();
    }

    /// Get vault path (if loaded)
    pub fn vault_path(&self) -> Option<PathBuf> {
        self.state.read().unwrap().vault_path.clone()
    }
    
    /// Get entry count
    pub fn entry_count(&self) -> ApiResult<usize> {
        let inner = self.state.read().unwrap();
        
        if inner.state != SessionState::Unlocked {
            return Err(ApiError::VaultLocked);
        }
        
        let manager = inner.entry_manager.as_ref()
            .ok_or(ApiError::InternalError)?;
        
        Ok(manager.list_entries().len())
    }
    
    /// List all entries
    pub fn list_entries(&self) -> ApiResult<Vec<(Uuid, String, EntryType, i64, i64)>> {
        let inner = self.state.read().unwrap();
        
        if inner.state != SessionState::Unlocked {
            return Err(ApiError::VaultLocked);
        }
        
        let manager = inner.entry_manager.as_ref()
            .ok_or(ApiError::InternalError)?;
        
        let entries = manager.list_entries()
            .iter()
            .map(|e| (e.id, e.name.clone(), e.entry_type, e.created_at, e.modified_at))
            .collect();
        
        Ok(entries)
    }
    
    /// Create a new entry (simplified for text entries)
    pub fn create_entry(&self, title: String, content: String) -> ApiResult<Uuid> {
        let mut inner = self.state.write().unwrap();
        
        if inner.state != SessionState::Unlocked {
            return Err(ApiError::VaultLocked);
        }
        
        let manager = inner.entry_manager.as_mut()
            .ok_or(ApiError::InternalError)?;
        
        // Use TextNote entry type for mobile app
        let entry_id = manager.create_entry(title, EntryType::TextNote, content.as_bytes())
            .map_err(ApiError::from)?;
        
        Ok(entry_id)
    }
    
    /// Read entry content
    pub fn read_entry(&self, id: &Uuid) -> ApiResult<Vec<u8>> {
        let inner = self.state.read().unwrap();
        
        if inner.state != SessionState::Unlocked {
            return Err(ApiError::VaultLocked);
        }
        
        let manager = inner.entry_manager.as_ref()
            .ok_or(ApiError::InternalError)?;
        
        manager.read_entry(id)
            .map_err(ApiError::from)
    }
    
    /// Update entry content
    pub fn update_entry(&self, id: &Uuid, content: &[u8]) -> ApiResult<()> {
        let mut inner = self.state.write().unwrap();
        
        if inner.state != SessionState::Unlocked {
            return Err(ApiError::VaultLocked);
        }
        
        let manager = inner.entry_manager.as_mut()
            .ok_or(ApiError::InternalError)?;
        
        manager.update_entry(id, content)
            .map_err(ApiError::from)
    }
    
    /// Delete an entry
    pub fn delete_entry(&self, id: &Uuid) -> ApiResult<()> {
        let mut inner = self.state.write().unwrap();
        
        if inner.state != SessionState::Unlocked {
            return Err(ApiError::VaultLocked);
        }
        
        let manager = inner.entry_manager.as_mut()
            .ok_or(ApiError::InternalError)?;
        
        manager.delete_entry(id)
            .map_err(ApiError::from)
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_lifecycle() {
        let session = Session::new();
        assert_eq!(session.state(), SessionState::Idle);

        // Create vault
        session.create_vault("test.vault", "password123").unwrap();
        assert_eq!(session.state(), SessionState::Unlocked);

        // Lock vault
        session.lock().unwrap();
        assert_eq!(session.state(), SessionState::Locked);

        // Unlock vault
        session.unlock("password123").unwrap();
        assert_eq!(session.state(), SessionState::Unlocked);

        // Close vault
        session.close().unwrap();
        assert_eq!(session.state(), SessionState::Idle);
    }

    #[test]
    fn test_auto_lock() {
        let config = SessionConfig {
            auto_lock_timeout: 1, // 1 second for testing
            ..Default::default()
        };
        let session = Session::with_config(config);

        session.create_vault("test.vault", "password123").unwrap();
        assert_eq!(session.state(), SessionState::Unlocked);

        // Wait for auto-lock
        std::thread::sleep(Duration::from_secs(2));
        session.check_auto_lock().unwrap();
        assert_eq!(session.state(), SessionState::Locked);
    }
}
