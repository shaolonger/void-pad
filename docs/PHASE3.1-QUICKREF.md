# VoidPad Phase 3.1 API Quick Reference

**API Version**: 1.0.0  
**Last Updated**: 2026-01-28

---

## Session Management

### Create Session

```rust
use voidpad_core::{Session, SessionConfig, SessionState};

// Default configuration (5 min auto-lock)
let session = Session::new();

// Custom configuration
let config = SessionConfig {
    auto_lock_timeout: 600, // 10 minutes
    duress_mode_enabled: false,
    platform: Platform::Desktop,
};
let session = Session::with_config(config);
```

### Vault Operations

```rust
use voidpad_core::{Session, ApiResult};

// Create new vault
session.create_vault("my_vault.vault", "secure_password")?;
// State: Unlocked

// Open existing vault (remains locked)
session.open_vault("existing.vault")?;
// State: Locked

// Unlock vault
session.unlock("secure_password")?;
// State: Unlocked

// Lock vault (clears key from memory)
session.lock()?;
// State: Locked

// Close vault (saves and clears everything)
session.close()?;
// State: Idle
```

### Auto-Lock

```rust
// Check and trigger auto-lock if timeout expired
session.check_auto_lock()?;

// Update activity timestamp (call on user interaction)
session.update_activity();
```

### Query State

```rust
// Get current state
let state = session.state();
match state {
    SessionState::Idle => println!("No vault loaded"),
    SessionState::Locked => println!("Vault locked"),
    SessionState::Unlocked => println!("Vault unlocked"),
}

// Get vault path (if loaded)
if let Some(path) = session.vault_path() {
    println!("Vault: {:?}", path);
}
```

---

## Error Handling

### Error Types

```rust
use voidpad_core::{ApiError, ApiResult};

fn handle_operation() -> ApiResult<()> {
    // ... operation ...
    Ok(())
}

// Error matching
match handle_operation() {
    Ok(()) => println!("Success"),
    Err(ApiError::InvalidInput(msg)) => eprintln!("Invalid input: {}", msg),
    Err(ApiError::VaultNotFound) => eprintln!("Vault not found"),
    Err(ApiError::AuthenticationFailed) => eprintln!("Wrong password"),
    Err(ApiError::VaultLocked) => eprintln!("Unlock required"),
    Err(ApiError::VaultAlreadyUnlocked) => eprintln!("Already unlocked"),
    Err(ApiError::CryptoError(msg)) => eprintln!("Crypto error: {}", msg),
    Err(ApiError::StorageError(msg)) => eprintln!("Storage error: {}", msg),
    Err(ApiError::EntryNotFound) => eprintln!("Entry not found"),
    Err(ApiError::EntryAlreadyExists) => eprintln!("Entry exists"),
    Err(ApiError::NotSupported(feature)) => {
        eprintln!("Not supported: {}", feature)
    }
    Err(ApiError::FileSizeExceeded { max, actual }) => {
        eprintln!("File too large: {} > {}", actual, max)
    }
    Err(ApiError::OutOfMemory) => eprintln!("Out of memory"),
    Err(ApiError::DataCorruption(msg)) => eprintln!("Data corrupted: {}", msg),
    Err(ApiError::InternalError) => eprintln!("Internal error"),
}
```

---

## Input Validation

### Manual Validation

```rust
use voidpad_core::api::validation::{
    validate_password,
    validate_vault_path,
    validate_entry_name,
    validate_file_size,
    sanitize_entry_name,
    Platform,
};

// Validate password
validate_password("my_password")?;

// Validate vault path
validate_vault_path("/path/to/vault.vault")?;

// Validate entry name
validate_entry_name("My Document")?;

// Validate file size for platform
validate_file_size(100_000_000, Platform::Web)?; // OK: 100MB on web
validate_file_size(200_000_000, Platform::Web)?; // ERROR: exceeds 100MB limit

// Sanitize entry name (trim + NFKC normalize)
let clean_name = sanitize_entry_name("  My File  ");
assert_eq!(clean_name, "My File");
```

### Platform Limits

```rust
use voidpad_core::api::validation::{Platform, limits};

// Desktop: unlimited
assert_eq!(limits::DESKTOP_MAX_FILE_SIZE, u64::MAX);

// Mobile: 4GB
assert_eq!(limits::MOBILE_MAX_FILE_SIZE, 4 * 1024 * 1024 * 1024);

// Web: 100MB
assert_eq!(limits::WEB_MAX_FILE_SIZE, 100 * 1024 * 1024);
```

---

## Configuration Constants

```rust
use voidpad_core::api::{
    API_VERSION,
    MAX_PASSWORD_LENGTH,
    MAX_ENTRY_NAME_LENGTH,
    MAX_PATH_LENGTH,
};

println!("API Version: {}", API_VERSION); // "1.0.0"
println!("Max password: {} bytes", MAX_PASSWORD_LENGTH); // 1024
println!("Max entry name: {} chars", MAX_ENTRY_NAME_LENGTH); // 512
println!("Max path: {} chars", MAX_PATH_LENGTH); // 4096
```

---

## Session Configuration

```rust
use voidpad_core::{SessionConfig, api::validation::Platform};

let config = SessionConfig {
    // Auto-lock timeout in seconds (0 = disabled)
    auto_lock_timeout: 300, // 5 minutes default
    
    // Enable duress mode (desktop/mobile only)
    duress_mode_enabled: false,
    
    // Platform type for validation
    platform: Platform::Desktop, // Desktop | Mobile | Web
};
```

### Platform-Specific Configs

```rust
// Desktop: default settings
let desktop_config = SessionConfig {
    auto_lock_timeout: 300,
    duress_mode_enabled: true, // ✓ Supported
    platform: Platform::Desktop,
};

// Mobile: default settings
let mobile_config = SessionConfig {
    auto_lock_timeout: 300,
    duress_mode_enabled: true, // ✓ Supported
    platform: Platform::Mobile,
};

// Web: restricted settings
let web_config = SessionConfig {
    auto_lock_timeout: 300, // ⚠️ Fixed to 5 min (not user-configurable)
    duress_mode_enabled: false, // ✗ Not supported
    platform: Platform::Web,
};
```

---

## Thread Safety

All Session operations are thread-safe:

```rust
use std::sync::Arc;
use std::thread;

let session = Arc::new(Session::new());

// Clone Arc for thread
let session_clone = Arc::clone(&session);
let handle = thread::spawn(move || {
    // Safe concurrent access
    session_clone.check_auto_lock()
});

handle.join().unwrap()?;
```

---

## Best Practices

### 1. Always Validate Input

```rust
// ✗ BAD: Direct use without validation
session.create_vault(&user_path, &user_password)?;

// ✓ GOOD: Validate first
use voidpad_core::api::validation::{validate_vault_path, validate_password};
validate_vault_path(&user_path)?;
validate_password(&user_password)?;
session.create_vault(&user_path, &user_password)?;
```

### 2. Handle Errors Appropriately

```rust
// ✗ BAD: Unwrap (panics on error)
session.unlock(password).unwrap();

// ✓ GOOD: Proper error handling
match session.unlock(password) {
    Ok(()) => show_unlocked_ui(),
    Err(ApiError::AuthenticationFailed) => show_password_error(),
    Err(e) => show_generic_error(&e.to_string()),
}
```

### 3. Call update_activity() on User Interaction

```rust
// Call on any user action to prevent premature auto-lock
session.update_activity();
```

### 4. Check Auto-Lock Periodically

```rust
// In your event loop or timer
loop {
    std::thread::sleep(Duration::from_secs(10));
    if let Err(e) = session.check_auto_lock() {
        eprintln!("Auto-lock check failed: {}", e);
    }
}
```

### 5. Always Close Session on Exit

```rust
// Ensure vault is saved and memory is cleared
if let Err(e) = session.close() {
    eprintln!("Failed to close session: {}", e);
}
```

---

## Security Notes

### Memory Protection

- Master keys are automatically zeroized when locked/closed
- Session uses `secrecy::Secret` for key storage
- Lock operation clears keys from memory immediately

### Password Handling

- Passwords are validated before use
- Passwords are zeroized after key derivation
- No password storage (only derived keys)

### Error Messages

- Internal details never exposed through API errors
- Safe error messages for user display
- Generic `InternalError` for unexpected cases

### Auto-Lock

- Default: 5 minutes
- Desktop/Mobile: user-configurable 1-30 minutes
- Web: fixed at 5 minutes (cannot be disabled)

---

## Platform Feature Matrix

| Feature | Desktop | Mobile | Web |
|---------|---------|--------|-----|
| Session management | ✓ | ✓ | ✓ |
| Password validation | ✓ | ✓ | ✓ |
| Auto-lock | ✓ | ✓ | ✓ (fixed 5min) |
| Duress mode | ✓ | ✓ | ✗ |
| File size | Unlimited | 4GB | 100MB |
| Memory protection | ✓ (mlock) | ⚠️ (limited) | ✗ |

---

## Common Patterns

### Create and Use Vault

```rust
let session = Session::new();

// Create
session.create_vault("my_vault.vault", "password")?;

// Use (add entries, etc.)
// ... operations ...

// Lock when done
session.lock()?;
```

### Open and Unlock Existing Vault

```rust
let session = Session::new();

// Open
session.open_vault("existing.vault")?;

// Unlock
session.unlock("password")?;

// Use
// ... operations ...

// Close (saves changes)
session.close()?;
```

### Sanitize User Input

```rust
use voidpad_core::api::validation::{
    sanitize_entry_name,
    validate_entry_name,
};

let user_input = "  My Document  ";
let clean = sanitize_entry_name(user_input);
validate_entry_name(&clean)?;

// Now safe to use
```

---

## FFI Integration Examples

### C-FFI (Tauri Desktop)

```rust
// Will be generated with cbindgen in Phase 3.2
#[no_mangle]
pub extern "C" fn voidpad_session_new() -> *mut Session {
    Box::into_raw(Box::new(Session::new()))
}

#[no_mangle]
pub extern "C" fn voidpad_session_free(session: *mut Session) {
    if !session.is_null() {
        unsafe { drop(Box::from_raw(session)) }
    }
}
```

### Dart-FFI (Flutter Mobile)

```rust
// Will be generated with flutter_rust_bridge in Phase 3.3
pub fn create_session() -> Session {
    Session::new()
}

pub fn session_create_vault(
    session: &Session,
    path: String,
    password: String,
) -> Result<(), ApiError> {
    session.create_vault(&path, &password)
}
```

### WASM (Web)

```rust
// Will be generated with wasm-bindgen in Phase 3.4
#[wasm_bindgen]
pub struct WasmSession {
    inner: Session,
}

#[wasm_bindgen]
impl WasmSession {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Session::with_config(SessionConfig {
                auto_lock_timeout: 300, // Fixed 5 min
                duress_mode_enabled: false,
                platform: Platform::Web,
            }),
        }
    }
}
```

---

## Additional Resources

- **Architecture**: `docs/architecture/05-deliverables-summary.md`
- **Development Plan**: `docs/architecture/DEVELOPMENT-PLAN.md`
- **Phase 3.1 Completion**: `docs/PHASE3.1-COMPLETION.md`
- **Security Review**: `docs/architecture/AUDIT-REPORT.md`

---

**Next**: Phase 3.2 - Desktop (Tauri) Integration 🚀
