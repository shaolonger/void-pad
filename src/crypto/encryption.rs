//! Symmetric encryption using XChaCha20-Poly1305
//!
//! Implements authenticated encryption with additional data (AEAD)
//! Reference: 05-deliverables-summary.md §2.1

use crate::{Error, Result, error::CryptoError};
use chacha20poly1305::{
    XChaCha20Poly1305, KeyInit,
    aead::{Aead, Payload},
};
use chacha20poly1305::aead::generic_array::GenericArray;
use rand::{RngCore, rngs::OsRng};
use subtle::ConstantTimeEq;

/// XChaCha20-Poly1305 key size (256-bit)
pub const KEY_SIZE: usize = 32;

/// XChaCha20-Poly1305 nonce size (192-bit)
pub const NONCE_SIZE: usize = 24;

/// MAC/tag size (128-bit)
pub const TAG_SIZE: usize = 16;

/// Generates a cryptographically secure random nonce
///
/// Uses OS CSPRNG (getrandom) to generate 192-bit nonce
///
/// # Security
/// - Uses platform CSPRNG (getrandom)
/// - Suitable for XChaCha20-Poly1305's extended nonce space
pub fn generate_nonce() -> Result<[u8; NONCE_SIZE]> {
    let mut nonce = [0u8; NONCE_SIZE];
    OsRng
        .try_fill_bytes(&mut nonce)
        .map_err(|_| Error::Crypto(CryptoError::RngFailed))?;
    Ok(nonce)
}

/// Constructs Additional Authenticated Data (AAD) for chunk encryption
///
/// # Arguments
/// * `chunk_sequence` - Sequence number of the chunk (for ordering)
/// * `entry_id` - Optional entry identifier
///
/// # Format
/// AAD = chunk_sequence (8 bytes) || entry_id (optional)
pub fn construct_aad(chunk_sequence: u64, entry_id: Option<&[u8]>) -> Vec<u8> {
    let mut aad = Vec::with_capacity(8 + entry_id.map_or(0, |id| id.len()));
    aad.extend_from_slice(&chunk_sequence.to_le_bytes());
    if let Some(id) = entry_id {
        aad.extend_from_slice(id);
    }
    aad
}

/// Encrypts data using XChaCha20-Poly1305 with AAD
///
/// # Arguments
/// * `key` - 256-bit encryption key
/// * `nonce` - 192-bit nonce (must be unique per encryption)
/// * `plaintext` - Data to encrypt
/// * `aad` - Additional authenticated data (not encrypted, but authenticated)
///
/// # Returns
/// Ciphertext with appended MAC tag
///
/// # Security
/// - Uses XChaCha20-Poly1305 AEAD
/// - Nonce must be unique for each encryption with the same key
/// - AAD is authenticated but not encrypted
pub fn encrypt_chunk(
    key: &[u8; KEY_SIZE],
    nonce: &[u8; NONCE_SIZE],
    plaintext: &[u8],
    aad: &[u8],
) -> Result<Vec<u8>> {
    // Create cipher instance
    let key_array = GenericArray::from_slice(key);
    let cipher = XChaCha20Poly1305::new(key_array);

    // Create nonce
    let nonce_array = GenericArray::from_slice(nonce);

    // Prepare payload with AAD
    let payload = Payload {
        msg: plaintext,
        aad,
    };

    // Encrypt
    let ciphertext = cipher
        .encrypt(nonce_array, payload)
        .map_err(|e| Error::Crypto(CryptoError::EncryptionFailed(e.to_string())))?;

    Ok(ciphertext)
}

/// Decrypts data using XChaCha20-Poly1305 with AAD verification
///
/// # Arguments
/// * `key` - 256-bit encryption key
/// * `nonce` - 192-bit nonce (same as used for encryption)
/// * `ciphertext` - Encrypted data with appended MAC tag
/// * `aad` - Additional authenticated data (must match encryption AAD)
///
/// # Returns
/// Decrypted plaintext
///
/// # Security
/// - Performs constant-time MAC verification
/// - Returns error if authentication fails (data tampering detected)
/// - AAD must match exactly what was used during encryption
pub fn decrypt_chunk(
    key: &[u8; KEY_SIZE],
    nonce: &[u8; NONCE_SIZE],
    ciphertext: &[u8],
    aad: &[u8],
) -> Result<Vec<u8>> {
    // Validate ciphertext is at least TAG_SIZE long
    if ciphertext.len() < TAG_SIZE {
        return Err(Error::Crypto(CryptoError::DecryptionFailed(
            "Ciphertext too short".to_string(),
        )));
    }

    // Create cipher instance
    let key_array = GenericArray::from_slice(key);
    let cipher = XChaCha20Poly1305::new(key_array);

    // Create nonce
    let nonce_array = GenericArray::from_slice(nonce);

    // Prepare payload with AAD
    let payload = Payload {
        msg: ciphertext,
        aad,
    };

    // Decrypt and verify MAC (constant-time)
    let plaintext = cipher
        .decrypt(nonce_array, payload)
        .map_err(|_| Error::AuthenticationFailed)?;

    Ok(plaintext)
}

/// Verifies MAC in constant time
///
/// This is primarily used internally by decrypt_chunk, but exposed
/// for testing and verification purposes.
pub fn verify_mac_constant_time(mac1: &[u8], mac2: &[u8]) -> bool {
    if mac1.len() != mac2.len() {
        return false;
    }

    // Use subtle crate for constant-time comparison
    mac1.ct_eq(mac2).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_nonce() {
        let nonce1 = generate_nonce().unwrap();
        let nonce2 = generate_nonce().unwrap();

        assert_eq!(nonce1.len(), NONCE_SIZE);
        assert_eq!(nonce2.len(), NONCE_SIZE);
        
        // Nonces should be different (extremely high probability)
        assert_ne!(nonce1, nonce2);
    }

    #[test]
    fn test_construct_aad_basic() {
        let aad = construct_aad(42, None);
        assert_eq!(aad.len(), 8);
        assert_eq!(aad, 42u64.to_le_bytes());
    }

    #[test]
    fn test_construct_aad_with_entry_id() {
        let entry_id = b"entry_123";
        let aad = construct_aad(100, Some(entry_id));
        
        assert_eq!(aad.len(), 8 + entry_id.len());
        assert_eq!(&aad[0..8], &100u64.to_le_bytes());
        assert_eq!(&aad[8..], entry_id);
    }

    #[test]
    fn test_encrypt_decrypt_basic() {
        let key = [1u8; KEY_SIZE];
        let nonce = [2u8; NONCE_SIZE];
        let plaintext = b"Hello, VoidPad!";
        let aad = construct_aad(0, None);

        // Encrypt
        let ciphertext = encrypt_chunk(&key, &nonce, plaintext, &aad).unwrap();
        
        // Ciphertext should be longer (includes MAC)
        assert_eq!(ciphertext.len(), plaintext.len() + TAG_SIZE);
        
        // Ciphertext should be different from plaintext
        assert_ne!(&ciphertext[..plaintext.len()], plaintext);

        // Decrypt
        let decrypted = decrypt_chunk(&key, &nonce, &ciphertext, &aad).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_encrypt_decrypt_with_aad() {
        let key = [42u8; KEY_SIZE];
        let nonce = generate_nonce().unwrap();
        let plaintext = b"Secret message with AAD";
        let entry_id = b"entry_xyz";
        let aad = construct_aad(123, Some(entry_id));

        let ciphertext = encrypt_chunk(&key, &nonce, plaintext, &aad).unwrap();
        let decrypted = decrypt_chunk(&key, &nonce, &ciphertext, &aad).unwrap();

        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_decrypt_fails_with_wrong_key() {
        let key1 = [1u8; KEY_SIZE];
        let key2 = [2u8; KEY_SIZE];
        let nonce = [0u8; NONCE_SIZE];
        let plaintext = b"Secret";
        let aad = &[];

        let ciphertext = encrypt_chunk(&key1, &nonce, plaintext, aad).unwrap();
        let result = decrypt_chunk(&key2, &nonce, &ciphertext, aad);

        assert!(result.is_err());
        assert!(matches!(result, Err(Error::AuthenticationFailed)));
    }

    #[test]
    fn test_decrypt_fails_with_wrong_nonce() {
        let key = [1u8; KEY_SIZE];
        let nonce1 = [1u8; NONCE_SIZE];
        let nonce2 = [2u8; NONCE_SIZE];
        let plaintext = b"Secret";
        let aad = &[];

        let ciphertext = encrypt_chunk(&key, &nonce1, plaintext, aad).unwrap();
        let result = decrypt_chunk(&key, &nonce2, &ciphertext, aad);

        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_fails_with_wrong_aad() {
        let key = [1u8; KEY_SIZE];
        let nonce = [0u8; NONCE_SIZE];
        let plaintext = b"Secret";
        let aad1 = construct_aad(1, None);
        let aad2 = construct_aad(2, None);

        let ciphertext = encrypt_chunk(&key, &nonce, plaintext, &aad1).unwrap();
        let result = decrypt_chunk(&key, &nonce, &ciphertext, &aad2);

        assert!(result.is_err());
        assert!(matches!(result, Err(Error::AuthenticationFailed)));
    }

    #[test]
    fn test_decrypt_fails_with_tampered_ciphertext() {
        let key = [1u8; KEY_SIZE];
        let nonce = [0u8; NONCE_SIZE];
        let plaintext = b"Secret message";
        let aad = &[];

        let mut ciphertext = encrypt_chunk(&key, &nonce, plaintext, aad).unwrap();
        
        // Tamper with ciphertext
        if !ciphertext.is_empty() {
            ciphertext[0] ^= 0x01;
        }

        let result = decrypt_chunk(&key, &nonce, &ciphertext, aad);
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_fails_with_short_ciphertext() {
        let key = [1u8; KEY_SIZE];
        let nonce = [0u8; NONCE_SIZE];
        let short_ciphertext = [0u8; TAG_SIZE - 1];
        let aad = &[];

        let result = decrypt_chunk(&key, &nonce, &short_ciphertext, aad);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_mac_constant_time() {
        let mac1 = [1, 2, 3, 4, 5, 6, 7, 8];
        let mac2 = [1, 2, 3, 4, 5, 6, 7, 8];
        let mac3 = [1, 2, 3, 4, 5, 6, 7, 9];

        assert!(verify_mac_constant_time(&mac1, &mac2));
        assert!(!verify_mac_constant_time(&mac1, &mac3));
    }

    #[test]
    fn test_encrypt_empty_plaintext() {
        let key = [0u8; KEY_SIZE];
        let nonce = [0u8; NONCE_SIZE];
        let plaintext = b"";
        let aad = &[];

        let ciphertext = encrypt_chunk(&key, &nonce, plaintext, aad).unwrap();
        
        // Even empty plaintext has MAC
        assert_eq!(ciphertext.len(), TAG_SIZE);

        let decrypted = decrypt_chunk(&key, &nonce, &ciphertext, aad).unwrap();
        assert_eq!(decrypted.len(), 0);
    }

    #[test]
    fn test_large_plaintext() {
        let key = [123u8; KEY_SIZE];
        let nonce = generate_nonce().unwrap();
        let plaintext = vec![0xAB; 1024 * 1024]; // 1 MB
        let aad = construct_aad(999, None);

        let ciphertext = encrypt_chunk(&key, &nonce, &plaintext, &aad).unwrap();
        let decrypted = decrypt_chunk(&key, &nonce, &ciphertext, &aad).unwrap();

        assert_eq!(decrypted, plaintext);
    }
}
