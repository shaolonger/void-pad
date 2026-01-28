//! Prefetch Buffer Pool
//!
//! Bounded memory buffer pool for streaming decryption with prefetching.
//! Ensures memory footprint stays constant regardless of file size.

use crate::Result;
use crate::memory::SecureBuffer;
use std::collections::VecDeque;

/// Prefetch pool configuration
#[derive(Debug, Clone)]
pub struct PrefetchConfig {
    /// Maximum number of chunks to buffer
    pub max_chunks: usize,
    
    /// Chunk size in bytes
    pub chunk_size: usize,
}

impl Default for PrefetchConfig {
    fn default() -> Self {
        Self {
            max_chunks: super::MAX_PREFETCH_CHUNKS,
            chunk_size: 4 * 1024 * 1024, // 4 MB default
        }
    }
}

/// Prefetch buffer entry
struct BufferEntry {
    /// Chunk sequence number
    sequence: u64,
    
    /// Decrypted plaintext in secure memory
    plaintext: SecureBuffer,
}

/// Prefetch buffer pool for streaming decryption
///
/// # Memory Management
/// - Bounded by `max_chunks` configuration
/// - Uses `SecureBuffer` for automatic zeroing
/// - LRU eviction when full
pub struct PrefetchPool {
    /// Configuration
    config: PrefetchConfig,
    
    /// Buffered chunks (FIFO queue)
    buffers: VecDeque<BufferEntry>,
    
    /// Current read position (chunk sequence)
    current_sequence: u64,
}

impl PrefetchPool {
    /// Create a new prefetch pool
    pub fn new(config: PrefetchConfig) -> Self {
        let max_chunks = config.max_chunks;
        Self {
            config,
            buffers: VecDeque::with_capacity(max_chunks),
            current_sequence: 0,
        }
    }
    
    /// Add a decrypted chunk to the pool
    ///
    /// # Arguments
    /// * `sequence` - Chunk sequence number
    /// * `plaintext` - Decrypted data
    ///
    /// # Behavior
    /// - If pool is full, evicts oldest chunk (LRU)
    /// - Automatically zeroes evicted buffers
    pub fn add_chunk(&mut self, sequence: u64, plaintext: Vec<u8>) -> Result<()> {
        use crate::memory::MlockPolicy;
        
        // Create secure buffer from plaintext
        let secure = SecureBuffer::from_vec(plaintext, MlockPolicy::WarnAndContinue)?;
        
        // Evict oldest if full
        if self.buffers.len() >= self.config.max_chunks {
            self.buffers.pop_front();
        }
        
        // Add new entry
        self.buffers.push_back(BufferEntry {
            sequence,
            plaintext: secure,
        });
        
        Ok(())
    }
    
    /// Get a chunk from the pool
    ///
    /// # Returns
    /// - `Some(&[u8])` if chunk is in pool
    /// - `None` if chunk not buffered
    pub fn get_chunk(&self, sequence: u64) -> Option<&[u8]> {
        self.buffers
            .iter()
            .find(|entry| entry.sequence == sequence)
            .map(|entry| entry.plaintext.as_slice())
    }
    
    /// Check if a chunk is in the pool
    pub fn contains(&self, sequence: u64) -> bool {
        self.buffers.iter().any(|entry| entry.sequence == sequence)
    }
    
    /// Get the number of buffered chunks
    pub fn len(&self) -> usize {
        self.buffers.len()
    }
    
    /// Check if pool is empty
    pub fn is_empty(&self) -> bool {
        self.buffers.is_empty()
    }
    
    /// Clear all buffers (secure wipe)
    pub fn clear(&mut self) {
        self.buffers.clear();
        // SecureBuffer Drop implementation handles zeroing
    }
    
    /// Get current read position
    pub fn current_sequence(&self) -> u64 {
        self.current_sequence
    }
    
    /// Set current read position
    pub fn set_sequence(&mut self, sequence: u64) {
        self.current_sequence = sequence;
    }
    
    /// Advance read position
    pub fn advance(&mut self) {
        self.current_sequence += 1;
    }
}

impl Drop for PrefetchPool {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prefetch_pool_creation() {
        let config = PrefetchConfig::default();
        let pool = PrefetchPool::new(config);
        
        assert_eq!(pool.len(), 0);
        assert!(pool.is_empty());
        assert_eq!(pool.current_sequence(), 0);
    }
    
    #[test]
    fn test_add_and_get_chunk() {
        let config = PrefetchConfig {
            max_chunks: 2,
            chunk_size: 1024,
        };
        let mut pool = PrefetchPool::new(config);
        
        let data1 = b"First chunk".to_vec();
        let data2 = b"Second chunk".to_vec();
        
        pool.add_chunk(0, data1.clone()).unwrap();
        pool.add_chunk(1, data2.clone()).unwrap();
        
        assert_eq!(pool.len(), 2);
        assert!(pool.contains(0));
        assert!(pool.contains(1));
        
        let chunk0 = pool.get_chunk(0).unwrap();
        assert_eq!(chunk0, b"First chunk");
        
        let chunk1 = pool.get_chunk(1).unwrap();
        assert_eq!(chunk1, b"Second chunk");
    }
    
    #[test]
    fn test_lru_eviction() {
        let config = PrefetchConfig {
            max_chunks: 2,
            chunk_size: 1024,
        };
        let mut pool = PrefetchPool::new(config);
        
        pool.add_chunk(0, b"Chunk 0".to_vec()).unwrap();
        pool.add_chunk(1, b"Chunk 1".to_vec()).unwrap();
        pool.add_chunk(2, b"Chunk 2".to_vec()).unwrap();
        
        // Pool should only have 2 chunks (oldest evicted)
        assert_eq!(pool.len(), 2);
        assert!(!pool.contains(0)); // Evicted
        assert!(pool.contains(1));
        assert!(pool.contains(2));
    }
    
    #[test]
    fn test_clear_pool() {
        let config = PrefetchConfig::default();
        let mut pool = PrefetchPool::new(config);
        
        pool.add_chunk(0, b"Data".to_vec()).unwrap();
        assert_eq!(pool.len(), 1);
        
        pool.clear();
        assert_eq!(pool.len(), 0);
        assert!(pool.is_empty());
    }
    
    #[test]
    fn test_sequence_tracking() {
        let config = PrefetchConfig::default();
        let mut pool = PrefetchPool::new(config);
        
        assert_eq!(pool.current_sequence(), 0);
        
        pool.advance();
        assert_eq!(pool.current_sequence(), 1);
        
        pool.set_sequence(10);
        assert_eq!(pool.current_sequence(), 10);
    }
}
