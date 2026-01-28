//! Streaming Decryption Module
//!
//! Implements "zero-disk-landing" policy for secure media playback:
//! - Prefetch buffer pool with bounded memory
//! - Seekable decryption for media files
//! - Memory-only decrypted content
//!
//! Reference: 02-data-architecture.md §3 - Streaming Decryption
//! Reference: DEVELOPMENT-PLAN.md Phase 4.1

mod buffer_pool;
mod seekable;

pub use buffer_pool::{PrefetchPool, PrefetchConfig};
pub use seekable::{SeekableDecryptor, ChunkMap};

/// Maximum number of chunks to prefetch ahead
pub const MAX_PREFETCH_CHUNKS: usize = 2;

/// Plaintext buffer lifetime before wiping (milliseconds)
pub const PLAINTEXT_BUFFER_LIFETIME_MS: u64 = 100;

/// Streaming decryption configuration
#[derive(Debug, Clone)]
pub struct StreamConfig {
    /// Maximum prefetch chunks
    pub max_prefetch: usize,
    
    /// Buffer lifetime in milliseconds
    pub buffer_lifetime_ms: u64,
    
    /// Enable prefetching
    pub enable_prefetch: bool,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            max_prefetch: MAX_PREFETCH_CHUNKS,
            buffer_lifetime_ms: PLAINTEXT_BUFFER_LIFETIME_MS,
            enable_prefetch: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_stream_config() {
        let config = StreamConfig::default();
        assert_eq!(config.max_prefetch, MAX_PREFETCH_CHUNKS);
        assert_eq!(config.buffer_lifetime_ms, PLAINTEXT_BUFFER_LIFETIME_MS);
        assert!(config.enable_prefetch);
    }
}
