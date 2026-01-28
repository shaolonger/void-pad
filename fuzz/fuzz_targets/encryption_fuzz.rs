//! Fuzz test for encryption/decryption
//!
//! Tests XChaCha20-Poly1305 AEAD for robustness

#![no_main]

use libfuzzer_sys::fuzz_target;
use voidpad_core::crypto::encryption::{encrypt_chunk, decrypt_chunk, KEY_SIZE, NONCE_SIZE};

fuzz_target!(|data: &[u8]| {
    // Need at least key + nonce + some plaintext
    if data.len() < KEY_SIZE + NONCE_SIZE + 1 {
        return;
    }

    // Split data
    let (key_bytes, rest) = data.split_at(KEY_SIZE);
    let (nonce_bytes, plaintext) = rest.split_at(NONCE_SIZE);

    let mut key = [0u8; KEY_SIZE];
    let mut nonce = [0u8; NONCE_SIZE];
    
    key.copy_from_slice(key_bytes);
    nonce.copy_from_slice(nonce_bytes);

    let aad = b"test_aad";

    // Should not panic
    if let Ok(ciphertext) = encrypt_chunk(&key, &nonce, plaintext, aad) {
        // Decryption should succeed with correct key/nonce/aad
        let _ = decrypt_chunk(&key, &nonce, &ciphertext, aad);
    }
});
