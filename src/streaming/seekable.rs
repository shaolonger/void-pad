//! Seekable Decryption for Media Files
//!
//! Provides random access to encrypted content for media playback.
//! Uses chunk maps to enable seeking without decrypting the entire file.

use crate::{Error, Result};
use crate::storage::Chunk;
use crate::streaming::buffer_pool::{PrefetchPool, PrefetchConfig};
use std::io::{self, Read, Seek, SeekFrom};

/// Chunk map for seeking
///
/// Stores chunk boundaries to enable random access to encrypted content.
#[derive(Debug, Clone)]
pub struct ChunkMap {
    /// File offset of each chunk (in bytes from start of content)
    pub chunk_offsets: Vec<u64>,
    
    /// Plaintext size of each chunk (in bytes)
    pub chunk_sizes: Vec<u32>,
}

impl ChunkMap {
    /// Create a new chunk map
    pub fn new() -> Self {
        Self {
            chunk_offsets: Vec::new(),
            chunk_sizes: Vec::new(),
        }
    }
    
    /// Add a chunk to the map
    pub fn add_chunk(&mut self, offset: u64, size: u32) {
        self.chunk_offsets.push(offset);
        self.chunk_sizes.push(size);
    }
    
    /// Find the chunk containing a target position
    ///
    /// # Returns
    /// `(chunk_index, offset_within_chunk)`
    pub fn find_chunk(&self, target_pos: u64) -> Result<(usize, u64)> {
        let mut cumulative = 0u64;
        
        for (i, &size) in self.chunk_sizes.iter().enumerate() {
            let chunk_end = cumulative + size as u64;
            
            if target_pos < chunk_end {
                let offset_within_chunk = target_pos - cumulative;
                return Ok((i, offset_within_chunk));
            }
            
            cumulative = chunk_end;
        }
        
        Err(Error::InvalidInput("Seek position out of bounds".to_string()))
    }
    
    /// Get total size of all chunks
    pub fn total_size(&self) -> u64 {
        self.chunk_sizes.iter().map(|&s| s as u64).sum()
    }
    
    /// Get number of chunks
    pub fn len(&self) -> usize {
        self.chunk_sizes.len()
    }
    
    /// Check if map is empty
    pub fn is_empty(&self) -> bool {
        self.chunk_sizes.is_empty()
    }
}

impl Default for ChunkMap {
    fn default() -> Self {
        Self::new()
    }
}

/// Seekable decryptor for streaming media playback
///
/// # Features
/// - Random access via chunk map
/// - Prefetch buffer pool for performance
/// - Bounded memory usage
/// - Zero-disk-landing policy
pub struct SeekableDecryptor {
    /// Chunks to decrypt
    chunks: Vec<Chunk>,
    
    /// Encryption key
    key: [u8; 32],
    
    /// Chunk map for seeking
    chunk_map: ChunkMap,
    
    /// Prefetch buffer pool
    pool: PrefetchPool,
    
    /// Current position in virtual stream (bytes)
    position: u64,
}

impl SeekableDecryptor {
    /// Create a new seekable decryptor
    ///
    /// # Arguments
    /// * `chunks` - Encrypted chunks
    /// * `key` - Decryption key
    /// * `chunk_map` - Chunk boundaries for seeking
    pub fn new(chunks: Vec<Chunk>, key: [u8; 32], chunk_map: ChunkMap) -> Self {
        let config = PrefetchConfig::default();
        
        Self {
            chunks,
            key,
            chunk_map,
            pool: PrefetchPool::new(config),
            position: 0,
        }
    }
    
    /// Create with custom prefetch configuration
    pub fn with_config(
        chunks: Vec<Chunk>,
        key: [u8; 32],
        chunk_map: ChunkMap,
        config: PrefetchConfig,
    ) -> Self {
        Self {
            chunks,
            key,
            chunk_map,
            pool: PrefetchPool::new(config),
            position: 0,
        }
    }
    
    /// Get total size
    pub fn total_size(&self) -> u64 {
        self.chunk_map.total_size()
    }
    
    /// Get current position
    pub fn position(&self) -> u64 {
        self.position
    }
    
    /// Decrypt a specific chunk on demand
    fn decrypt_chunk(&mut self, chunk_index: usize) -> Result<Vec<u8>> {
        if chunk_index >= self.chunks.len() {
            return Err(Error::InvalidInput("Chunk index out of bounds".to_string()));
        }
        
        // Check if already in pool
        if let Some(data) = self.pool.get_chunk(chunk_index as u64) {
            return Ok(data.to_vec());
        }
        
        // Decrypt chunk
        let chunk = &self.chunks[chunk_index];
        let plaintext = chunk.decrypt(&self.key)?;
        
        // Add to pool
        self.pool.add_chunk(chunk_index as u64, plaintext.clone())?;
        
        Ok(plaintext)
    }
    
    /// Read data at current position
    fn read_internal(&mut self, buf: &mut [u8]) -> Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        
        // Find current chunk
        let (chunk_idx, offset_in_chunk) = self.chunk_map.find_chunk(self.position)?;
        
        // Decrypt chunk
        let plaintext = self.decrypt_chunk(chunk_idx)?;
        
        // Calculate bytes to copy
        let available = plaintext.len().saturating_sub(offset_in_chunk as usize);
        let to_copy = available.min(buf.len());
        
        if to_copy == 0 {
            return Ok(0); // EOF
        }
        
        // Copy data
        let start = offset_in_chunk as usize;
        let end = start + to_copy;
        buf[..to_copy].copy_from_slice(&plaintext[start..end]);
        
        // Update position
        self.position += to_copy as u64;
        
        Ok(to_copy)
    }
}

impl Read for SeekableDecryptor {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read_internal(buf)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))
    }
}

impl Seek for SeekableDecryptor {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let new_pos = match pos {
            SeekFrom::Start(offset) => offset as i64,
            SeekFrom::Current(offset) => self.position as i64 + offset,
            SeekFrom::End(offset) => self.total_size() as i64 + offset,
        };
        
        if new_pos < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Negative seek position",
            ));
        }
        
        let new_pos = new_pos as u64;
        
        if new_pos > self.total_size() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Seek beyond end of file",
            ));
        }
        
        self.position = new_pos;
        Ok(self.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_map_creation() {
        let mut map = ChunkMap::new();
        
        map.add_chunk(0, 1024);
        map.add_chunk(1024, 2048);
        map.add_chunk(3072, 512);
        
        assert_eq!(map.len(), 3);
        assert_eq!(map.total_size(), 1024 + 2048 + 512);
    }
    
    #[test]
    fn test_find_chunk() {
        let mut map = ChunkMap::new();
        map.add_chunk(0, 1000);
        map.add_chunk(1000, 2000);
        map.add_chunk(3000, 1000);
        
        // First chunk
        let (idx, offset) = map.find_chunk(500).unwrap();
        assert_eq!(idx, 0);
        assert_eq!(offset, 500);
        
        // Second chunk
        let (idx, offset) = map.find_chunk(2000).unwrap();
        assert_eq!(idx, 1);
        assert_eq!(offset, 1000);
        
        // Third chunk
        let (idx, offset) = map.find_chunk(3500).unwrap();
        assert_eq!(idx, 2);
        assert_eq!(offset, 500);
    }
    
    #[test]
    fn test_find_chunk_out_of_bounds() {
        let mut map = ChunkMap::new();
        map.add_chunk(0, 1000);
        
        let result = map.find_chunk(2000);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_seekable_decryptor_creation() {
        let key = [0x42u8; 32];
        let chunks = vec![
            Chunk::encrypt(0, b"Test data", &key).unwrap(),
        ];
        
        let mut map = ChunkMap::new();
        map.add_chunk(0, 9);
        
        let decryptor = SeekableDecryptor::new(chunks, key, map);
        
        assert_eq!(decryptor.total_size(), 9);
        assert_eq!(decryptor.position(), 0);
    }
    
    #[test]
    fn test_read_from_seekable() {
        let key = [0x42u8; 32];
        let data = b"Hello, VoidPad!";
        let chunks = vec![
            Chunk::encrypt(0, data, &key).unwrap(),
        ];
        
        let mut map = ChunkMap::new();
        map.add_chunk(0, data.len() as u32);
        
        let mut decryptor = SeekableDecryptor::new(chunks, key, map);
        
        let mut buf = [0u8; 15];
        let n = decryptor.read(&mut buf).unwrap();
        
        assert_eq!(n, 15);
        assert_eq!(&buf, data);
    }
    
    #[test]
    fn test_seek_and_read() {
        let key = [0x42u8; 32];
        let data = b"0123456789ABCDEF";
        let chunks = vec![
            Chunk::encrypt(0, data, &key).unwrap(),
        ];
        
        let mut map = ChunkMap::new();
        map.add_chunk(0, data.len() as u32);
        
        let mut decryptor = SeekableDecryptor::new(chunks, key, map);
        
        // Seek to middle
        let pos = decryptor.seek(SeekFrom::Start(5)).unwrap();
        assert_eq!(pos, 5);
        
        // Read from middle
        let mut buf = [0u8; 5];
        let n = decryptor.read(&mut buf).unwrap();
        assert_eq!(n, 5);
        assert_eq!(&buf, b"56789");
        
        // Seek from current
        decryptor.seek(SeekFrom::Current(-3)).unwrap();
        let n = decryptor.read(&mut buf).unwrap();
        assert_eq!(n, 5);
        assert_eq!(&buf, b"789AB");
    }
    
    #[test]
    fn test_seek_from_end() {
        let key = [0x42u8; 32];
        let data = b"0123456789";
        let chunks = vec![
            Chunk::encrypt(0, data, &key).unwrap(),
        ];
        
        let mut map = ChunkMap::new();
        map.add_chunk(0, data.len() as u32);
        
        let mut decryptor = SeekableDecryptor::new(chunks, key, map);
        
        // Seek from end
        decryptor.seek(SeekFrom::End(-3)).unwrap();
        
        let mut buf = [0u8; 3];
        let n = decryptor.read(&mut buf).unwrap();
        assert_eq!(n, 3);
        assert_eq!(&buf, b"789");
    }
}
