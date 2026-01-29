# Phase 3.2 Quick Reference - Desktop (Tauri) Integration

## Project Structure
```
desktop-app/
├── src-tauri/          # Rust backend
│   ├── src/
│   │   ├── lib.rs      # Tauri app entry
│   │   ├── main.rs     # Binary entry
│   │   └── commands.rs # IPC commands
│   ├── Cargo.toml      # Backend deps
│   └── tauri.conf.json # App config
├── src/                # Svelte frontend
│   ├── main.js         # App mount
│   └── App.svelte      # Main component
├── package.json        # Frontend deps
└── vite.config.js      # Build config
```

## Commands Reference

### Development
```powershell
# Start dev server with hot reload
cd desktop-app
cargo tauri dev

# Build release binary
cargo tauri build

# Frontend only
npm run dev

# Backend only
cd src-tauri
cargo build
```

### IPC Commands (Rust)

#### 1. get_session_state
```rust
#[tauri::command]
async fn get_session_state(state: State<'_, AppState>) 
    -> Result<ApiResponse<SessionStateResponse>, String>
```
**Returns:** `{ state: "NoVault" | "Locked" | "Unlocked", vault_path?: string }`

#### 2. create_vault
```rust
#[tauri::command]
async fn create_vault(path: String, password: String, state: State<'_, AppState>) 
    -> Result<ApiResponse<String>, String>
```
**Args:** `path` (file path), `password` (plaintext)  
**Returns:** Success message string

#### 3. open_vault
```rust
#[tauri::command]
async fn open_vault(path: String, state: State<'_, AppState>) 
    -> Result<ApiResponse<String>, String>
```
**Args:** `path` (file path)  
**Returns:** Success message string  
**State:** NoVault → Locked

#### 4. unlock_vault
```rust
#[tauri::command]
async fn unlock_vault(password: String, state: State<'_, AppState>) 
    -> Result<ApiResponse<String>, String>
```
**Args:** `password` (plaintext)  
**Returns:** Success message string  
**State:** Locked → Unlocked

#### 5. lock_vault
```rust
#[tauri::command]
async fn lock_vault(state: State<'_, AppState>) 
    -> Result<ApiResponse<String>, String>
```
**Returns:** Success message string  
**State:** Unlocked → Locked

#### 6. close_vault
```rust
#[tauri::command]
async fn close_vault(state: State<'_, AppState>) 
    -> Result<ApiResponse<String>, String>
```
**Returns:** Success message string  
**State:** Locked/Unlocked → NoVault

#### 7. update_activity
```rust
#[tauri::command]
async fn update_activity(state: State<'_, AppState>) 
    -> Result<ApiResponse<String>, String>
```
**Returns:** Success message string  
**Purpose:** Reset auto-lock timer

#### 8. check_auto_lock
```rust
#[tauri::command]
async fn check_auto_lock(state: State<'_, AppState>) 
    -> Result<ApiResponse<bool>, String>
```
**Returns:** `true` if should lock, `false` otherwise

### IPC Usage (Frontend - Svelte)

```javascript
import { invoke } from '@tauri-apps/api/core';

// Get session state
const response = await invoke('get_session_state');
if (response.ok) {
  console.log(response.ok.state);       // "NoVault" | "Locked" | "Unlocked"
  console.log(response.ok.vault_path);  // "/path/to/vault.vpad" or null
} else {
  console.error(response.error);
}

// Create vault
const result = await invoke('create_vault', {
  path: '/home/user/my-vault.vpad',
  password: 'secure-password-123'
});

// Open vault
await invoke('open_vault', { path: '/home/user/my-vault.vpad' });

// Unlock vault
await invoke('unlock_vault', { password: 'secure-password-123' });

// Lock vault
await invoke('lock_vault');

// Close vault
await invoke('close_vault');

// Update activity (prevent auto-lock)
await invoke('update_activity');

// Check if should auto-lock
const shouldLock = await invoke('check_auto_lock');
if (shouldLock.ok) {
  // Lock the vault
}
```

## Type Definitions

### ApiResponse<T>
```rust
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum ApiResponse<T> {
    Ok(T),
    Error(String),
}
```

**JSON Output:**
```json
// Success
{ "status": "ok", "ok": { /* data */ } }

// Error
{ "status": "error", "error": "Error message" }
```

### SessionStateResponse
```rust
#[derive(Serialize)]
pub struct SessionStateResponse {
    pub state: String,           // "NoVault" | "Locked" | "Unlocked"
    pub vault_path: Option<String>,
}
```

### AppState
```rust
pub struct AppState {
    pub session: Mutex<Session>,
}
```

## Configuration Files

### tauri.conf.json
```json
{
  "productName": "VoidPad",
  "identifier": "com.voidpad.desktop",
  "version": "0.1.0",
  "build": {
    "frontendDist": "../dist",
    "devUrl": "http://localhost:1420",
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build"
  },
  "app": {
    "windows": [{
      "title": "VoidPad - Secure Notebook",
      "width": 1200,
      "height": 800,
      "decorations": false
    }],
    "security": {
      "csp": "default-src 'self'; script-src 'self' 'unsafe-inline'"
    }
  }
}
```

### Cargo.toml (src-tauri)
```toml
[package]
name = "voidpad-desktop"
version = "0.1.0"

[lib]
name = "voidpad_desktop_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[dependencies]
voidpad_core = { path = "../../" }
tauri = { version = "2.0", features = ["macos-private-api"] }
tauri-plugin-log = "2.0.0-rc"
tauri-plugin-fs = "2.0.0-rc"
tauri-plugin-dialog = "2.0.0-rc"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.35", features = ["rt-multi-thread", "macros", "sync"] }
anyhow = "1.0"
env_logger = "0.11"
```

### package.json
```json
{
  "name": "voidpad-desktop",
  "version": "0.1.0",
  "scripts": {
    "dev": "vite",
    "build": "vite build"
  },
  "devDependencies": {
    "@sveltejs/vite-plugin-svelte": "^3.0.0",
    "svelte": "^4.2.0",
    "vite": "^5.0.0"
  },
  "dependencies": {
    "@tauri-apps/api": "^2.0.0",
    "@tauri-apps/plugin-dialog": "^2.0.0",
    "@tauri-apps/plugin-fs": "^2.0.0",
    "@tauri-apps/plugin-log": "^2.0.0"
  }
}
```

## State Transitions

```
NoVault
  └─ create_vault(path, password) ────→ Unlocked
  └─ open_vault(path) ─────────────→ Locked

Locked
  └─ unlock_vault(password) ───────→ Unlocked
  └─ close_vault() ────────────────→ NoVault

Unlocked
  └─ lock_vault() ─────────────────→ Locked
  └─ close_vault() ────────────────→ NoVault
  └─ check_auto_lock() = true ─────→ Locked (auto)
```

## Error Handling Patterns

### Frontend (Svelte)
```javascript
try {
  const response = await invoke('command_name', args);
  if (response.ok) {
    // Handle success
    const data = response.ok;
  } else {
    // Handle error
    showError(response.error);
  }
} catch (e) {
  // Handle IPC failure
  showError(`IPC Error: ${e}`);
}
```

### Backend (Rust)
```rust
#[tauri::command]
async fn my_command(state: State<'_, AppState>) -> Result<ApiResponse<T>, String> {
    let session = state.session.lock().await;
    let result = session.some_operation();
    Ok(ApiResponse::from(result))  // Auto-converts Result<T, ApiError>
}
```

## Build Targets

### Development
```powershell
cargo tauri dev
# Creates: target/debug/voidpad-desktop.exe
# Hot reload: Enabled
# Optimizations: Disabled
```

### Release
```powershell
cargo tauri build
# Creates: 
#   Windows: target/release/voidpad-desktop.exe + installer
#   macOS: target/release/VoidPad.app + .dmg
#   Linux: target/release/voidpad-desktop + .deb/.rpm
```

## Debugging

### Rust Backend Logs
```rust
// In commands.rs
log::info!("Session state: {:?}", state);
log::error!("Failed to unlock: {}", e);
```

```powershell
# Set log level
$env:RUST_LOG="debug"
cargo tauri dev
```

### Frontend Console
```javascript
// In App.svelte
console.log('Session state:', sessionState);
console.error('Error:', error);
```

### Tauri DevTools
- Open DevTools: `Ctrl+Shift+I` (Windows/Linux) or `Cmd+Option+I` (macOS)
- Console shows frontend logs
- Network tab shows IPC calls (if enabled)

## Common Issues

### Port Already in Use
```
Error: Port 1420 already in use
```
**Fix:** Change port in `vite.config.js` or kill process on 1420

### Frontend Dist Missing
```
Error: frontendDist path doesn't exist
```
**Fix:** Run `npm run build` first, or use `cargo tauri dev` (auto-builds)

### IPC Command Not Found
```
Error: Command not found: my_command
```
**Fix:** Register in `lib.rs` `.invoke_handler()` array

### Mutex Lock Deadlock
```
Error: Thread blocked waiting for Mutex
```
**Fix:** Don't hold Mutex across await points:
```rust
// Bad
let session = state.session.lock().await;
some_async_fn().await;  // Still holding lock!

// Good
let result = {
    let session = state.session.lock().await;
    session.some_operation()
};
some_async_fn().await;  // Lock released
```

## Performance Tips

1. **Minimize Mutex Lock Duration**
   ```rust
   // Extract data quickly, then release lock
   let data = {
       let session = state.session.lock().await;
       session.get_data().clone()
   };
   process(data);  // Lock no longer held
   ```

2. **Batch IPC Calls**
   ```javascript
   // Instead of 3 calls:
   await invoke('get_state');
   await invoke('get_config');
   await invoke('get_stats');
   
   // Use one call:
   await invoke('get_all_data');  // Returns { state, config, stats }
   ```

3. **Debounce Activity Updates**
   ```javascript
   let activityTimeout;
   function updateActivity() {
       clearTimeout(activityTimeout);
       activityTimeout = setTimeout(() => {
           invoke('update_activity');
       }, 1000);  // Only update every 1s
   }
   ```

## Security Checklist

- [x] Passwords never logged
- [x] Session state behind Mutex
- [x] CSP configured in tauri.conf.json
- [ ] Rate limiting on unlock attempts (TODO)
- [ ] Memory wiping after command execution (TODO)
- [ ] Audit logging (TODO)

## Quick Links

- [Tauri Documentation](https://v2.tauri.app/)
- [Svelte Documentation](https://svelte.dev/docs)
- [Vite Documentation](https://vite.dev/)
- [voidpad_core API Reference](../src/api/mod.rs)
- [Phase 3.2 Completion Report](PHASE3.2-COMPLETION.md)
