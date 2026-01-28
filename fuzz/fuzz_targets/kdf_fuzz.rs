//! Fuzz test for key derivation functions
//!
//! Tests Argon2id and BLAKE3-KDF for robustness against arbitrary inputs

#![no_main]

use libfuzzer_sys::fuzz_target;
use voidpad_core::crypto::kdf::{derive_master_key, Argon2Params, SALT_SIZE};

fuzz_target!(|data: &[u8]| {
    // Split data into password and salt portions
    if data.len() < SALT_SIZE + 1 {
        return;
    }

    let (password, salt_bytes) = data.split_at(data.len() - SALT_SIZE);
    
    // Ensure password is not empty
    if password.is_empty() {
        return;
    }

    let mut salt = [0u8; SALT_SIZE];
    salt.copy_from_slice(salt_bytes);

    // Use minimal parameters for fuzzing speed
    let params = Argon2Params {
        memory_kb: 8 * 1024, // 8 MB
        iterations: 1,
        parallelism: 1,
    };

    // Should not panic regardless of input
    let _ = derive_master_key(password.to_vec(), &salt, &params);
});
