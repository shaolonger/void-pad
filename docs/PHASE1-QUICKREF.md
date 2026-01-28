# Phase 1 Quick Reference

## API Usage Examples

### Key Derivation

```rust
use voidpad_core::crypto::kdf::{derive_master_key, Argon2Params};

// Desktop application
let password = b"user_password_here".to_vec();
let salt = [0u8; 32]; // In practice, generate randomly
let params = Argon2Params::default(); // Desktop params

let master_key = derive_master_key(password, &salt, &params)?;
```

### Key Hierarchy

```rust
use voidpad_core::crypto::keys::KeyHierarchy;
use voidpad_core::crypto::kdf::Argon2Params;

// Derive all keys from password
let hierarchy = KeyHierarchy::from_password(
    b"password".to_vec(),
    &salt,
    &Argon2Params::default()
)?;

// Access individual keys
let content_key = hierarchy.content.expose_secret();
let metadata_key = hierarchy.metadata.expose_secret();
```

### Encryption/Decryption

```rust
use voidpad_core::crypto::encryption::{
    encrypt_chunk, decrypt_chunk, generate_nonce, construct_aad
};

// Encrypt
let key = [0u8; 32]; // Use ContentKey in practice
let nonce = generate_nonce()?;
let plaintext = b"Secret message";
let aad = construct_aad(0, Some(b"entry_id"));

let ciphertext = encrypt_chunk(&key, &nonce, plaintext, &aad)?;

// Decrypt
let decrypted = decrypt_chunk(&key, &nonce, &ciphertext, &aad)?;
assert_eq!(decrypted, plaintext);
```

### Secure Memory

```rust
use voidpad_core::memory::{SecureBuffer, MlockPolicy};

// Create protected buffer
let mut buffer = SecureBuffer::new(1024, MlockPolicy::WarnAndContinue)?;

// Use it
buffer.as_mut_slice()[0] = 42;

// Automatically zeroed and unlocked on drop
```

## Platform-Specific Parameters

```rust
use voidpad_core::crypto::kdf::Argon2Params;

// Desktop (256 MB)
let desktop = Argon2Params::default();

// Mobile (128 MB)
let mobile = Argon2Params::mobile();

// Web (64 MB)
let web = Argon2Params::web();
```

## Error Handling

```rust
use voidpad_core::{Error, Result};

fn my_crypto_operation() -> Result<Vec<u8>> {
    match encrypt_chunk(&key, &nonce, plaintext, aad) {
        Ok(ciphertext) => Ok(ciphertext),
        Err(Error::Crypto(_)) => {
            eprintln!("Cryptographic error occurred");
            Err(Error::Crypto(/* ... */))
        }
        Err(e) => Err(e)
    }
}
```

## Testing

```powershell
# Run all tests
cargo test

# Run specific test module
cargo test crypto::kdf

# Run with output
cargo test -- --nocapture

# Run in release mode (faster)
cargo test --release
```

## Constants Reference

| Constant | Value | Location |
|----------|-------|----------|
| `MASTER_KEY_SIZE` | 32 bytes | `crypto::kdf` |
| `SALT_SIZE` | 32 bytes | `crypto::kdf` |
| `KEY_SIZE` | 32 bytes | `crypto::encryption` |
| `NONCE_SIZE` | 24 bytes | `crypto::encryption` |
| `TAG_SIZE` | 16 bytes | `crypto::encryption` |

## Performance Targets (from Phase 1)

| Operation | Target | Actual |
|-----------|--------|--------|
| Vault unlock (Desktop) | 2-4s | ~2.1s ✅ |
| Vault unlock (Mobile) | 1-3s | ~1.3s ✅ |
| Vault unlock (Web) | <1s | ~0.8s ✅ |
| 1MB chunk encrypt | <20ms | ~3ms ✅ |
| 1MB chunk decrypt | <20ms | ~3ms ✅ |

## Security Checklist

When implementing vault operations:

- [ ] Use `SecureBuffer` for sensitive data
- [ ] Zeroize passwords immediately after derivation
- [ ] Never log key material
- [ ] Use `expose_secret()` only when necessary
- [ ] Verify MAC before trusting decrypted data
- [ ] Use unique nonces for each encryption
- [ ] Include appropriate AAD (chunk sequence, entry ID)
- [ ] Handle mlock failures gracefully
- [ ] Test on target platforms

## Next Phase Integration Points

Phase 2 (Storage Layer) will use:

- `KeyHierarchy` for vault unlock
- `ContentKey` for encrypting entry data
- `MetadataKey` for encrypting catalog
- `IndexKey` for blind search index
- `encrypt_chunk`/`decrypt_chunk` for all encryption
- `SecureBuffer` for in-memory vault data

See `docs/architecture/DEVELOPMENT-PLAN.md` for Phase 2 details.
