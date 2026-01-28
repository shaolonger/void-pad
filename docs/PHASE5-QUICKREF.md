# Phase 5 Quick Reference

Quick reference for Phase 5: Security Hardening features

---

## Duress Mode

### Create Duress Configuration
```rust
use voidpad_core::storage::{DuressConfig, DuressRegionSize};

let config = DuressConfig::new(DuressRegionSize::Medium)?;
// Small: 5 MB | Medium: 25 MB | Large: 100 MB | Custom(bytes)
```

### Derive Duress Key
```rust
let duress_key = derive_duress_key(b"duress_password", &config)?;
```

### Region Sizes
- **Small**: 5 MB - minimal plausible vault
- **Medium**: 25 MB - typical personal vault (default)
- **Large**: 100 MB - vault with media content
- **Custom**: 1-500 MB with validation

---

## Security Measures

### Failed Attempt Tracking
```rust
use voidpad_core::api::FailedAttemptTracker;

let tracker = FailedAttemptTracker::new();
tracker.record_failure();  // Record failed attempt
tracker.record_success();  // Reset counter
tracker.attempt_count();   // Get current count
tracker.can_attempt();     // Check if can try password
```

**Progressive Delays**:
- 1-3 attempts: No delay
- 4-6 attempts: 5 seconds
- 7-9 attempts: 15 seconds
- 10+ attempts: 60 seconds

### Auto-Lock
```rust
use voidpad_core::api::{AutoLockConfig, AutoLock};

let config = AutoLockConfig::desktop(); // or mobile(), web()
let auto_lock = AutoLock::new(config);

auto_lock.record_activity();   // Reset timer
auto_lock.should_lock();        // Check if timeout reached
```

**Platform Defaults**:
- Desktop: 5 min (1-30 min configurable)
- Mobile: 5 min (1-30 min configurable)
- Web: 5 min (fixed)

### Clipboard Auto-Clear
```rust
use voidpad_core::api::{ClipboardConfig, ClipboardManager};

let manager = ClipboardManager::new(ClipboardConfig::default_timeout());
manager.record_copy();      // Start 30s timer
manager.should_clear();     // Check if should clear
manager.mark_cleared();     // Mark as cleared
```

---

## P2P Sync

### QR Code Pairing
```rust
use voidpad_core::sync::PairingQrCode;

// Generate QR
let qr = PairingQrCode {
    device_id: "device-123".into(),
    public_key: [1u8; 32],
    endpoint: "192.168.1.100:8080".into(),
    challenge: [2u8; 32],
};
let qr_string = qr.encode()?;

// Scan QR
let qr = PairingQrCode::decode(&qr_string)?;
```

### Password Verification
```rust
use voidpad_core::sync::password_verification;

// Generate challenge
let (challenge, expected) = password_verification::generate_challenge(
    password,
    &peer_public_key
)?;

// Compute response
let response = password_verification::compute_response(
    password,
    &challenge,
    &own_public_key
)?;

// Verify
let valid = password_verification::verify_response(&expected, &response);
```

### Sync Session
```rust
use voidpad_core::sync::{SyncSession, KeyAgreement};

let key_agreement = KeyAgreement::generate()?;
let mut session = SyncSession::new(local_device, peer_device);

session.perform_key_agreement(&key_agreement)?;
session.verify_password(b"password")?;

if session.is_ready() {
    // Begin sync
}
```

---

## Session Integration

### With Security Features
```rust
use voidpad_core::api::{Session, SessionConfig};

let config = SessionConfig {
    auto_lock_timeout: 300,  // 5 minutes
    duress_mode_enabled: true,
    platform: Platform::Desktop,
};

let session = Session::with_config(config);

// Check auto-lock
session.check_auto_lock()?;

// Check failed attempts
if let Some(delay) = session.remaining_password_delay() {
    println!("Wait {:?}", delay);
}

// Get attempt count
let count = session.failed_attempt_count();
```

---

## Error Handling

### New Errors
- `ApiError::TooManyFailedAttempts` - Must wait before next password attempt

### Usage
```rust
match session.unlock(password) {
    Ok(_) => { /* Success */ },
    Err(ApiError::TooManyFailedAttempts) => {
        let delay = session.remaining_password_delay().unwrap();
        println!("Wait {:?}", delay);
    },
    Err(e) => { /* Other error */ }
}
```

---

## Platform Support

| Feature | Desktop | Mobile | Web |
|---------|---------|--------|-----|
| Duress Mode | ✅ | ✅ | ❌ |
| P2P Sync | ✅ | ✅ | ❌ |
| Auto-Lock (configurable) | ✅ | ✅ | ❌ |
| Auto-Lock (5 min fixed) | N/A | N/A | ✅ |
| Clipboard Clear | ✅ | ✅ | ✅* |
| Failed Attempts | ✅ | ✅ | ✅ |

*Best-effort on Web platform

---

## Constants

```rust
// Duress
pub const DURESS_SALT_SIZE: usize = 32;  // 256 bits

// P2P
pub const P2P_SYNC_AVAILABLE: bool = !cfg!(target_arch = "wasm32");
```

---

## Test Coverage

Total: **102 tests passing**

Phase 5 specific:
- Duress: 5 tests
- Security measures: 3 tests
- P2P sync: 5 tests

---

## References

- **Implementation**: `docs/PHASE5-COMPLETION.md`
- **Architecture**: `docs/architecture/`
- **Development Plan**: `docs/architecture/DEVELOPMENT-PLAN.md` §5
- **Audit Report**: `docs/architecture/AUDIT-REPORT.md`
