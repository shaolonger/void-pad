//! Chunk Management
//!
//! Implements encrypted chunk structure with:
//! - Nonce (24 bytes for XChaCha20-Poly1305)
//! - Ciphertext (variable size)
//! - MAC/Authentication tag (16 bytes)
//! - Sequence numbers in AAD
//!
//! Chunk sizes per entry type (DEVELOPMENT-PLAN.md §2.2):
//! - Text Notes: 64 KB
//! - Images/Audio: 1 MB
//! - Video/Generic: 4 MB
//!
//! Reference: 05-deliverables-summary.md §5.3

use crate::{Error, Result};
use crate::crypto::encryption::{encrypt_chunk, decrypt_chunk};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Nonce size for XChaCha20-Poly1305 (192 bits)
pub const NONCE_SIZE: usize = 24;

/// Authentication tag size (128 bits)
pub const TAG_SIZE: usize = 16;

/// Chunk size configurations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkSize {
    /// Text notes: 64 KB
    Text = 64 * 1024,
    
    /// Images and audio: 1 MB
    Media = 1024 * 1024,
    
    /// Video and generic files: 4 MB
    Large = 4 * 1024 * 1024,
}

impl ChunkSize {
    /// Get chunk size in bytes
    pub const fn bytes(&self) -> usize {
        *self as usize
    }
    
    /// Get recommended chunk size for content type
    pub fn for_content_type(content_type: &str) -> Self {
        if content_type.starts_with("text/") {
            Self::Text
        } else if content_type.starts_with("image/") || content_type.starts_with("audio/") {
            Self::Media
        } else {
            Self::Large
        }
    }
}

/// Chunk configuration
#[derive(Debug, Clone)]
pub struct ChunkConfig {
    /// Maximum chunk size
    pub max_size: ChunkSize,
    
    /// Whether to enable compression
    pub compress: bool,
}

impl Default for ChunkConfig {
    fn default() -> Self {
        Self {
            max_size: ChunkSize::Large,
            compress: false,
        }
    }
}

/// Encrypted chunk structure
///
/// Layout:
/// ```text
/// Offset | Size      | Field
/// -------|-----------|------
/// 0      | 24        | Nonce (XChaCha20)
/// 24     | variable  | Ciphertext
/// 24+len | 16        | Authentication tag
/// ```
#[derive(Debug, Clone, Zeroize, ZeroizeOnDrop)]
pub struct Chunk {
    /// Chunk sequence number (used in AAD)
    pub sequence: u64,
    
    /// Nonce for encryption
    #[zeroize(skip)]
    pub nonce: [u8; NONCE_SIZE],
    
    /// Encrypted data
    pub ciphertext: Vec<u8>,
    
    /// Authentication tag
    #[zeroize(skip)]
    pub tag: [u8; TAG_SIZE],
}

impl Chunk {
    /// Minimum chunk overhead (nonce + tag)
    pub const OVERHEAD: usize = NONCE_SIZE + TAG_SIZE;
    
    /// Create a new encrypted chunk from plaintext
    ///
    /// # Arguments
    /// * `sequence` - Chunk sequence number
    /// * `plaintext` - Data to encrypt
    /// * `key` - Encryption key (256 bits)
    ///
    /// # Security
    /// - Uses OS CSPRNG for nonce generation
    /// - Includes sequence number in AAD to prevent reordering attacks
    pub fn encrypt(sequence: u64, plaintext: &[u8], key: &[u8; 32]) -> Result<Self> {
        use rand::RngCore;
        
        // Generate random nonce
        let mut nonce = [0u8; NONCE_SIZE];
        rand::thread_rng().fill_bytes(&mut nonce);
        
        // Construct AAD with sequence number
        let aad = Self::construct_aad(sequence);
        
        // Encrypt the data
        let mut ciphertext = encrypt_chunk(key, &nonce, plaintext, &aad)?;
        
        // Extract tag (last 16 bytes)
        let tag_start = ciphertext.len() - 16;
        let mut tag = [0u8; TAG_SIZE];
        tag.copy_from_slice(&ciphertext[tag_start..]);
        ciphertext.truncate(tag_start);
        
        Ok(Self {
            sequence,
            nonce,
            ciphertext,
            tag,
        })
    }
    
    /// Decrypt chunk to plaintext
    ///
    /// # Arguments
    /// * `key` - Decryption key (256 bits)
    ///
    /// # Security
    /// - Verifies authentication tag in constant time
    /// - Validates sequence number from AAD
    pub fn decrypt(&self, key: &[u8; 32]) -> Result<Vec<u8>> {
        // Construct AAD with sequence number
        let aad = Self::construct_aad(self.sequence);
        
        // Reconstruct ciphertext with tag for decryption
        let mut full_ciphertext = self.ciphertext.clone();
        full_ciphertext.extend_from_slice(&self.tag);
        
        // Decrypt and verify
        decrypt_chunk(key, &self.nonce, &full_ciphertext, &aad)
    }
    
    /// Construct Additional Authenticated Data (AAD)
    fn construct_aad(sequence: u64) -> Vec<u8> {
        let mut aad = Vec::with_capacity(16);
        aad.extend_from_slice(b"CHUNK");
        aad.extend_from_slice(&sequence.to_le_bytes());
        aad
    }
    
    /// Serialize chunk to bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::OVERHEAD + self.ciphertext.len());
        
        // Nonce
        bytes.extend_from_slice(&self.nonce);
        
        // Ciphertext
        bytes.extend_from_slice(&self.ciphertext);
        
        // Tag
        bytes.extend_from_slice(&self.tag);
        
        bytes
    }
    
    /// Parse chunk from bytes
    pub fn from_bytes(sequence: u64, data: &[u8]) -> Result<Self> {
        if data.len() < Self::OVERHEAD {
            return Err(Error::InvalidChunk("Chunk too short".into()));
        }
        
        // Parse nonce
        let mut nonce = [0u8; NONCE_SIZE];
        nonce.copy_from_slice(&data[0..NONCE_SIZE]);
        
        // Parse ciphertext
        let ciphertext_len = data.len() - Self::OVERHEAD;
        let ciphertext = data[NONCE_SIZE..NONCE_SIZE + ciphertext_len].to_vec();
        
        // Parse tag
        let mut tag = [0u8; TAG_SIZE];
        tag.copy_from_slice(&data[data.len() - TAG_SIZE..]);
        
        Ok(Self {
            sequence,
            nonce,
            ciphertext,
            tag,
        })
    }
    
    /// Get total size of chunk in bytes
    pub fn size(&self) -> usize {
        Self::OVERHEAD + self.ciphertext.len()
    }
}

/// Chunked data reader for streaming decryption
pub struct ChunkReader {
    /// Chunk sequence
    chunks: Vec<Chunk>,
    
    /// Current position in bytes
    position: usize,
    
    /// Decryption key
    #[allow(dead_code)]
    key: [u8; 32],
}

impl ChunkReader {
    /// Create a new chunk reader
    pub fn new(chunks: Vec<Chunk>, key: [u8; 32]) -> Self {
        Self {
            chunks,
            position: 0,
            key,
        }
    }
    
    /// Get total size of all chunks
    pub fn total_size(&self) -> usize {
        self.chunks.iter().map(|c| c.ciphertext.len()).sum()
    }
    
    /// Read decrypted data at current position
    pub fn read(&mut self, buf: &mut [u8], key: &[u8; 32]) -> Result<usize> {
        let mut bytes_read = 0;
        
        for chunk in &self.chunks {
            if bytes_read >= buf.len() {
                break;
            }
            
            let plaintext = chunk.decrypt(key)?;
            let available = plaintext.len().saturating_sub(self.position);
            let to_copy = available.min(buf.len() - bytes_read);
            
            buf[bytes_read..bytes_read + to_copy]
                .copy_from_slice(&plaintext[self.position..self.position + to_copy]);
            
            bytes_read += to_copy;
            self.position += to_copy;
        }
        
        Ok(bytes_read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_chunk_size_for_content_type() {
        assert_eq!(ChunkSize::for_content_type("text/plain"), ChunkSize::Text);
        assert_eq!(ChunkSize::for_content_type("image/png"), ChunkSize::Media);
        assert_eq!(ChunkSize::for_content_type("video/mp4"), ChunkSize::Large);
    }
    
    #[test]
    fn test_chunk_encrypt_decrypt() {
        let key = [0x42u8; 32];
        let plaintext = b"Hello, VoidPad!";
        
        let chunk = Chunk::encrypt(0, plaintext, &key).unwrap();
        let decrypted = chunk.decrypt(&key).unwrap();
        
        assert_eq!(decrypted, plaintext);
    }
    
    #[test]
    fn test_chunk_roundtrip() {
        let key = [0x42u8; 32];
        let plaintext = b"Test data for chunk serialization";
        
        let chunk = Chunk::encrypt(42, plaintext, &key).unwrap();
        let bytes = chunk.to_bytes();
        let parsed = Chunk::from_bytes(42, &bytes).unwrap();
        
        assert_eq!(parsed.sequence, chunk.sequence);
        assert_eq!(parsed.nonce, chunk.nonce);
        assert_eq!(parsed.ciphertext, chunk.ciphertext);
        assert_eq!(parsed.tag, chunk.tag);
    }
    
    #[test]
    fn test_chunk_wrong_key() {
        let key1 = [0x42u8; 32];
        let key2 = [0x43u8; 32];
        let plaintext = b"Secret data";
        
        let chunk = Chunk::encrypt(0, plaintext, &key1).unwrap();
        let result = chunk.decrypt(&key2);
        
        assert!(result.is_err());
    }
    
    #[test]
    fn test_aad_prevents_reordering() {
        let key = [0x42u8; 32];
        let plaintext = b"Chunk data";
        
        let chunk1 = Chunk::encrypt(1, plaintext, &key).unwrap();
        
        // Try to decrypt with wrong sequence number
        let mut chunk2 = chunk1.clone();
        chunk2.sequence = 2;
        
        let result = chunk2.decrypt(&key);
        assert!(result.is_err());
    }
}
