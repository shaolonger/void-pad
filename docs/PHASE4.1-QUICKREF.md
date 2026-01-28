# VoidPad Phase 4.1 Quick Reference

**Streaming Decryption Module**

---

## Module Structure

```rust
use voidpad_core::streaming::{
    SeekableDecryptor,
    ChunkMap,
    PrefetchPool,
    PrefetchConfig,
    StreamConfig,
};
```

---

## Prefetch Buffer Pool

### Basic Usage

```rust
use voidpad_core::streaming::{PrefetchPool, PrefetchConfig};

// Create with default config (2 chunks, 4MB each)
let config = PrefetchConfig::default();
let mut pool = PrefetchPool::new(config);

// Custom configuration
let config = PrefetchConfig {
    max_chunks: 4,           // Buffer 4 chunks
    chunk_size: 1024 * 1024, // 1 MB chunks
};
let mut pool = PrefetchPool::new(config);
```

### Operations

```rust
// Add decrypted chunk (automatic SecureBuffer wrapping)
pool.add_chunk(sequence_num, plaintext_vec)?;

// Retrieve chunk (zero-copy reference)
if let Some(data) = pool.get_chunk(sequence_num) {
    // Use data
}

// Check if chunk is buffered
if pool.contains(sequence_num) {
    // Chunk is in pool
}

// Manage read position
pool.advance();                    // Increment sequence
pool.set_sequence(10);             // Jump to sequence
let pos = pool.current_sequence(); // Get current

// Clear all buffers (secure wipe)
pool.clear();

// Get pool info
let count = pool.len();
let empty = pool.is_empty();
```

### Memory Management

- **Bounded**: Maximum `max_chunks` in memory
- **LRU Eviction**: Oldest chunk removed when full
- **Secure Zeroing**: Automatic via `SecureBuffer`
- **Drop Safe**: Clears all buffers on drop

---

## Seekable Decryption

### Chunk Map Setup

```rust
use voidpad_core::streaming::ChunkMap;

// Create chunk map
let mut map = ChunkMap::new();

// Add chunks (offset, size)
map.add_chunk(0, 4096);      // Chunk 0: bytes 0-4095
map.add_chunk(4096, 4096);   // Chunk 1: bytes 4096-8191
map.add_chunk(8192, 2048);   // Chunk 2: bytes 8192-10239

// Query map
let total = map.total_size();        // 10240 bytes
let count = map.len();               // 3 chunks
let (idx, offset) = map.find_chunk(5000)?; // Returns (1, 904)
```

### SeekableDecryptor

```rust
use voidpad_core::streaming::SeekableDecryptor;
use voidpad_core::storage::Chunk;
use std::io::{Read, Seek, SeekFrom};

// Create decryptor
let chunks: Vec<Chunk> = /* encrypted chunks */;
let key = [0u8; 32];  // Entry decryption key
let map = ChunkMap::new();

let mut decryptor = SeekableDecryptor::new(chunks, key, map);

// With custom prefetch config
let config = PrefetchConfig { max_chunks: 4, chunk_size: 1024 * 1024 };
let mut decryptor = SeekableDecryptor::with_config(chunks, key, map, config);
```

### Reading Data

```rust
use std::io::Read;

// Sequential read
let mut buffer = vec![0u8; 1024];
let bytes_read = decryptor.read(&mut buffer)?;

// Read exact amount
use std::io::Read;
decryptor.read_exact(&mut buffer)?;

// Read to end
let mut all_data = Vec::new();
decryptor.read_to_end(&mut all_data)?;

// Read to string (for text)
let mut text = String::new();
decryptor.read_to_string(&mut text)?;
```

### Seeking

```rust
use std::io::{Seek, SeekFrom};

// Seek from start
decryptor.seek(SeekFrom::Start(1024))?;

// Seek from current position
decryptor.seek(SeekFrom::Current(100))?;   // Forward
decryptor.seek(SeekFrom::Current(-50))?;   // Backward

// Seek from end
decryptor.seek(SeekFrom::End(-256))?;      // Last 256 bytes

// Get position
let pos = decryptor.position();
```

---

## Stream Configuration

```rust
use voidpad_core::streaming::{
    StreamConfig,
    MAX_PREFETCH_CHUNKS,
    PLAINTEXT_BUFFER_LIFETIME_MS,
};

// Default configuration
let config = StreamConfig::default();
// - max_prefetch: 2
// - buffer_lifetime_ms: 100
// - enable_prefetch: true

// Custom configuration
let config = StreamConfig {
    max_prefetch: 4,
    buffer_lifetime_ms: 200,
    enable_prefetch: true,
};
```

---

## Complete Examples

### Streaming Media File

```rust
use voidpad_core::streaming::{SeekableDecryptor, ChunkMap, PrefetchConfig};
use voidpad_core::storage::entry::EntryManager;
use std::io::{Read, Seek, SeekFrom};

// Load entry from vault
let entry_id = "...";
let entry = manager.get_entry(&entry_id)?;

// Build chunk map
let mut map = ChunkMap::new();
let mut offset = 0u64;
for chunk in &entry.chunks {
    map.add_chunk(offset, chunk.plaintext_size);
    offset += chunk.plaintext_size as u64;
}

// Create seekable decryptor
let key = entry.key;
let chunks = entry.chunks.clone();
let mut decryptor = SeekableDecryptor::new(chunks, key, map);

// Play from middle (skip intro)
decryptor.seek(SeekFrom::Start(60_000))?; // Skip 60KB

// Read chunks for playback
let mut buffer = vec![0u8; 4096];
loop {
    match decryptor.read(&mut buffer) {
        Ok(0) => break,    // EOF
        Ok(n) => {
            // Send buffer[..n] to media decoder
            play_audio_chunk(&buffer[..n]);
        }
        Err(e) => return Err(e),
    }
}
```

### Image Thumbnail Generator

```rust
use voidpad_core::streaming::SeekableDecryptor;
use std::io::Read;

// Decrypt entire image (small file)
let mut decryptor = SeekableDecryptor::new(chunks, key, map);

let mut image_data = Vec::new();
decryptor.read_to_end(&mut image_data)?;

// Generate thumbnail in-memory
let thumbnail = generate_thumbnail(&image_data, 128, 128)?;

// No temp files, automatic cleanup
drop(decryptor); // Secure wipe
```

### Text Editor with Streaming

```rust
use voidpad_core::streaming::SeekableDecryptor;
use std::io::Read;

// Create decryptor for note
let mut decryptor = SeekableDecryptor::new(chunks, key, map);

// Read into string
let mut content = String::new();
decryptor.read_to_string(&mut content)?;

// Edit content
content.push_str("\n\nNew paragraph");

// Re-encrypt on save (separate operation)
manager.update_entry(&entry_id, content.as_bytes())?;
```

---

## Integration with Storage Layer

```rust
use voidpad_core::storage::Chunk;
use voidpad_core::streaming::{SeekableDecryptor, ChunkMap};

// Chunks from storage layer
let chunks: Vec<Chunk> = /* from entry */;
let key = [0u8; 32];  // From entry key derivation

// Build chunk map from chunks
let mut map = ChunkMap::new();
let mut offset = 0u64;
for chunk in &chunks {
    // Decrypt once to get size (or store in metadata)
    let plaintext = chunk.decrypt(&key)?;
    map.add_chunk(offset, plaintext.len() as u32);
    offset += plaintext.len() as u64;
}

// Use with seekable decryptor
let decryptor = SeekableDecryptor::new(chunks, key, map);
```

---

## Security Notes

1. **Memory Safety**
   - All plaintext stored in `SecureBuffer` (mlock'd)
   - Automatic zeroing on drop and eviction
   - Bounded memory footprint

2. **Zero-Disk-Landing**
   - No temporary files created
   - No disk caching of plaintext
   - Platform-agnostic (pure Rust)

3. **Cryptographic Integrity**
   - Reuses `Chunk::decrypt()` (XChaCha20-Poly1305)
   - Poly1305 MAC verification per chunk
   - Sequence numbers prevent reordering

4. **Best Practices**
   - Keep `SeekableDecryptor` lifetime short
   - Clear prefetch pool when switching files
   - Use bounded buffers for large files

---

## Performance Guidelines

### Chunk Size Selection

```rust
// Text notes (frequent small updates)
let config = PrefetchConfig {
    chunk_size: 64 * 1024,  // 64 KB
    max_chunks: 2,
};

// Images/Audio (moderate size)
let config = PrefetchConfig {
    chunk_size: 1024 * 1024, // 1 MB
    max_chunks: 2,
};

// Video (large sequential access)
let config = PrefetchConfig {
    chunk_size: 4 * 1024 * 1024, // 4 MB
    max_chunks: 2,
};
```

### Memory Budget

```rust
// Calculate memory usage
let memory_mb = (config.max_chunks * config.chunk_size) / (1024 * 1024);

// Example: 2 chunks × 4 MB = 8 MB
```

### Seek Optimization

```rust
// Sequential access: no seeking needed
while decryptor.read(&mut buffer)? > 0 {
    // Process buffer
}

// Random access: minimize seeks
let positions = vec![1000, 5000, 10000];
for pos in positions {
    decryptor.seek(SeekFrom::Start(pos))?;
    decryptor.read(&mut buffer)?;
}
```

---

## Error Handling

```rust
use voidpad_core::{Error, Result};
use std::io;

// Decryption errors
match decryptor.read(&mut buffer) {
    Ok(n) => { /* Process n bytes */ },
    Err(e) => match e.kind() {
        io::ErrorKind::UnexpectedEof => {
            // Reached end of file
        },
        io::ErrorKind::InvalidInput => {
            // Bad seek position or corrupted chunk
        },
        _ => {
            // Decryption failed (wrong key, tampered data)
        }
    }
}

// Chunk map errors
match map.find_chunk(position) {
    Ok((idx, offset)) => { /* Use chunk */ },
    Err(Error::InvalidInput(msg)) => {
        // Position out of bounds
    },
    Err(e) => { /* Other error */ }
}
```

---

## Testing Utilities

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use voidpad_core::storage::Chunk;
    
    fn create_test_decryptor(data: &[u8]) -> SeekableDecryptor {
        let key = [0x42u8; 32];
        let chunk = Chunk::encrypt(0, data, &key).unwrap();
        
        let mut map = ChunkMap::new();
        map.add_chunk(0, data.len() as u32);
        
        SeekableDecryptor::new(vec![chunk], key, map)
    }
    
    #[test]
    fn test_custom_decryptor() {
        let mut dec = create_test_decryptor(b"Test data");
        let mut buf = [0u8; 9];
        assert_eq!(dec.read(&mut buf).unwrap(), 9);
        assert_eq!(&buf, b"Test data");
    }
}
```

---

## Constants Reference

```rust
// Maximum prefetch chunks
pub const MAX_PREFETCH_CHUNKS: usize = 2;

// Buffer lifetime (milliseconds)
pub const PLAINTEXT_BUFFER_LIFETIME_MS: u64 = 100;

// Chunk sizes (from storage layer)
const TEXT_CHUNK_SIZE: usize = 64 * 1024;       // 64 KB
const MEDIA_CHUNK_SIZE: usize = 1024 * 1024;    // 1 MB  
const LARGE_CHUNK_SIZE: usize = 4 * 1024 * 1024; // 4 MB
```

---

## Next Steps

- **Phase 4.2**: Use `SeekableDecryptor` for text editor
- **Phase 4.3**: Integrate with image/audio/video viewers
- **Phase 4.4**: Stream search index for large vaults

---

**Quick Reference Version**: 1.0  
**Last Updated**: 2026-01-28  
**See Also**: [PHASE4.1-COMPLETION.md](PHASE4.1-COMPLETION.md)
