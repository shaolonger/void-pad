# VoidPad High-Performance Data Architecture

**Version**: 1.0.0  
**Classification**: Technical Design Document  
**Last Updated**: 2026-01-28

---

## 1. Vault Container Format

### 1.1 File Structure Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                         .vault FILE                             │
├─────────────────────────────────────────────────────────────────┤
│  HEADER (256 bytes, partially encrypted)                        │
│  ├── Magic Number: "VOIDPAD\x00" (8 bytes)                      │
│  ├── Format Version: u32 LE (4 bytes)                           │
│  ├── Feature Flags: u64 LE (8 bytes)                            │
│  ├── Primary Salt: [u8; 32]                                     │
│  ├── Duress Salt: [u8; 32]                                      │
│  ├── Argon2 Params: { m: u32, t: u32, p: u32 } (12 bytes)       │
│  ├── Header Nonce: [u8; 24]                                     │
│  ├── Encrypted Header Extension: [u8; 96]                       │
│  │   └── Contains: wrapped keys, creation timestamp, etc.       │
│  ├── Header MAC: [u8; 16]                                       │
│  └── Reserved: [u8; 24]                                         │
├─────────────────────────────────────────────────────────────────┤
│  CATALOG (variable size, encrypted)                             │
│  ├── Catalog Nonce: [u8; 24]                                    │
│  ├── Catalog Length: u64 LE                                     │
│  ├── Encrypted Catalog Data                                     │
│  │   ├── Entry Count: u64                                       │
│  │   ├── Entry Index Table                                      │
│  │   │   └── [{ id, type, offset, size, flags }...]             │
│  │   ├── Folder Tree (encrypted names)                          │
│  │   └── Tag Index                                              │
│  └── Catalog MAC: [u8; 16]                                      │
├─────────────────────────────────────────────────────────────────┤
│  ENTRY BLOCKS (variable, independently encrypted)               │
│  ├── Entry 1                                                    │
│  │   ├── Entry Header (64 bytes)                                │
│  │   │   ├── Entry ID: UUID (16 bytes)                          │
│  │   │   ├── Entry Type: u8                                     │
│  │   │   ├── Chunk Count: u32                                   │
│  │   │   ├── Total Size: u64                                    │
│  │   │   ├── Wrapped Entry Key: [u8; 32 + 16] (key + MAC)       │
│  │   │   └── Entry Nonce: [u8; 24]                              │
│  │   └── Chunks                                                 │
│  │       ├── Chunk 0: { nonce, data, mac }                      │
│  │       ├── Chunk 1: { nonce, data, mac }                      │
│  │       └── ...                                                │
│  ├── Entry 2                                                    │
│  └── ...                                                        │
├─────────────────────────────────────────────────────────────────┤
│  SEARCH INDEX (optional, encrypted)                             │
│  ├── Index Nonce: [u8; 24]                                      │
│  ├── Encrypted Index Data                                       │
│  └── Index MAC: [u8; 16]                                        │
├─────────────────────────────────────────────────────────────────┤
│  DURESS REGION (optional, indistinguishable from padding)       │
│  └── Structure mirrors primary vault                            │
├─────────────────────────────────────────────────────────────────┤
│  PADDING (random data to obscure actual content size)           │
└─────────────────────────────────────────────────────────────────┘
```

### 1.2 Entry Types

| Type ID | Name | Max Size | Chunking |
|---------|------|----------|----------|
| 0x01 | Text Note | 16 MB | Single chunk |
| 0x02 | Rich Text | 64 MB | 1 MB chunks |
| 0x03 | Image | 256 MB | 1 MB chunks |
| 0x04 | Audio | 4 GB | 1 MB chunks |
| 0x05 | Video | Unlimited | 4 MB chunks |
| 0x06 | PDF | 1 GB | 1 MB chunks |
| 0x07 | Generic File | Unlimited | 4 MB chunks |
| 0x10 | OCR Metadata | 64 MB | Single chunk |

### 1.3 Chunk Design

**Chunk Header** (40 bytes per chunk):
```rust
struct ChunkHeader {
    chunk_index: u32,        // Sequence number (prevents reordering)
    chunk_size: u32,         // Actual data size (before encryption)
    nonce: [u8; 24],         // Unique per chunk
    // Followed by encrypted data + 16-byte Poly1305 MAC
}
```

**Chunk Size Selection**:

| Content Type | Chunk Size | Rationale |
|--------------|------------|-----------|
| Text/Small | 64 KB | Low overhead for small updates |
| Image/Audio | 1 MB | Balance between random access and overhead |
| Video | 4 MB | Reduce header overhead; streaming optimized |

**Authentication**:
- Each chunk authenticated independently
- Additional Authenticated Data (AAD) includes: `entry_id || chunk_index`
- Prevents cross-entry chunk substitution

### 1.4 Version Migration

```rust
enum VaultVersion {
    V1 = 1,  // Initial release
    // Future versions defined here
}

impl Vault {
    fn migrate(self) -> Result<Vault, MigrationError> {
        match self.version {
            VaultVersion::V1 => Ok(self), // Current, no migration
            // Future: V1 -> V2 migration logic
        }
    }
}
```

**Migration Principles**:
1. Always forward-compatible (new app reads old vaults)
2. Migration is explicit, never automatic
3. Original vault preserved until migration confirmed
4. Cryptographic re-keying optional during migration

---

## 2. Storage & Indexing

### 2.1 Encrypted Metadata Storage

**Metadata stored in Catalog**:
- Entry names (encrypted)
- Creation/modification timestamps (encrypted)
- Tags and folder assignments (encrypted)
- MIME type (encrypted)
- Entry size (encrypted, prevents size-based inference)

**Metadata NOT stored**:
- Original filename
- Original path
- Any system metadata (no EXIF preservation by default)

### 2.2 Encrypted Full-Text Search Index

**Design**: Encrypted inverted index using blind indexing

```
┌─────────────────────────────────────────────────────────┐
│  SEARCH INDEX STRUCTURE                                 │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  Tokenization Pipeline:                                 │
│  ┌─────────┐    ┌──────────┐    ┌──────────────────┐   │
│  │ Content │ -> │ Unicode  │ -> │ BLAKE3-KDF Token │   │
│  │ (plain) │    │ Normalize│    │ (deterministic)  │   │
│  └─────────┘    └──────────┘    └──────────────────┘   │
│                                                         │
│  Index Storage:                                         │
│  ┌───────────────────────────────────────────────────┐ │
│  │  Token Hash          │  Encrypted Entry ID List   │ │
│  ├───────────────────────────────────────────────────┤ │
│  │  H(k, "hello")       │  Enc([e1, e5, e12])        │ │
│  │  H(k, "world")       │  Enc([e1, e7])             │ │
│  │  H(k, "security")    │  Enc([e3, e8, e9, e15])    │ │
│  └───────────────────────────────────────────────────┘ │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

**Token Derivation**:
```rust
fn derive_search_token(index_key: &[u8; 32], word: &str) -> [u8; 32] {
    // Normalize: lowercase, Unicode NFKC
    let normalized = word.to_lowercase().nfkc().collect::<String>();
    // Derive deterministic token
    blake3::derive_key("voidpad.search.token.v1", index_key, normalized.as_bytes())
}
```

**Security Properties**:
- Same word always produces same token (searchable)
- Token reveals nothing about plaintext (one-way)
- Token-to-entry mapping encrypted
- Frequency analysis partially possible (mitigated by padding)

**Limitations**:
- No fuzzy matching (exact tokens only)
- No substring search
- Leaks: number of unique tokens, search patterns

### 2.3 Index Rebuild Strategy

**When to Rebuild**:
- On explicit user request
- After corruption detection
- After version migration

**Rebuild Process**:
```rust
async fn rebuild_index(vault: &mut Vault, master_key: &MasterKey) -> Result<()> {
    let new_index = SearchIndex::new();
    
    for entry in vault.entries() {
        // Stream decrypt entry
        let content = vault.decrypt_entry_streaming(entry.id, master_key)?;
        
        // Extract text (OCR for images, metadata for files)
        let text = extract_searchable_text(&content, entry.entry_type)?;
        
        // Tokenize and add to index
        for token in tokenize(&text) {
            new_index.add(derive_search_token(&master_key.index_key, &token), entry.id);
        }
    }
    
    // Atomic replacement
    vault.replace_index(new_index)?;
    Ok(())
}
```

### 2.4 Corruption Detection & Recovery

**Detection Mechanisms**:
1. Header magic number validation
2. Poly1305 MAC verification on every encrypted block
3. Catalog integrity check on vault open
4. Chunk sequence number validation

**Recovery Strategy**:

| Corruption Type | Detection | Recovery |
|-----------------|-----------|----------|
| Header corruption | Magic number mismatch | Fail; vault unrecoverable |
| Catalog corruption | MAC failure | Rebuild from entry scan |
| Entry corruption | Chunk MAC failure | Mark entry as corrupted |
| Index corruption | MAC failure | Rebuild index |
| Partial write | Incomplete chunk | Rollback to last good state |

**Journaling**:
```rust
struct WriteJournal {
    pending_ops: Vec<JournalEntry>,
}

enum JournalEntry {
    CreateEntry { id: Uuid, header: EntryHeader },
    AppendChunk { entry_id: Uuid, chunk_index: u32, data: Vec<u8> },
    UpdateCatalog { new_catalog: Catalog },
    Commit,
}

impl WriteJournal {
    fn apply_or_rollback(&self, vault: &mut Vault) -> Result<()> {
        // On crash recovery: complete pending ops or rollback
    }
}
```

---

## 3. Streaming Decryption ("Zero-Disk-Landing")

### 3.1 Design Goals

1. **Decrypted data never touches disk**
2. **Memory footprint bounded** (regardless of file size)
3. **Seekable for media playback**
4. **Platform-agnostic** (works on all targets)

### 3.2 Pipeline Architecture

```
┌───────────────────────────────────────────────────────────────────┐
│                    STREAMING DECRYPTION PIPELINE                  │
├───────────────────────────────────────────────────────────────────┤
│                                                                   │
│  .vault file                                                      │
│       │                                                           │
│       ▼                                                           │
│  ┌─────────────────┐                                              │
│  │  Chunk Reader   │  ← Read encrypted chunk from disk            │
│  │  (async I/O)    │                                              │
│  └────────┬────────┘                                              │
│           │                                                       │
│           ▼                                                       │
│  ┌─────────────────┐                                              │
│  │  Chunk Buffer   │  ← Bounded buffer (2 chunks ahead)           │
│  │  (mlock'd)      │                                              │
│  └────────┬────────┘                                              │
│           │                                                       │
│           ▼                                                       │
│  ┌─────────────────┐                                              │
│  │  Decryptor      │  ← XChaCha20-Poly1305 decrypt + verify       │
│  │  (constant-time)│                                              │
│  └────────┬────────┘                                              │
│           │                                                       │
│           ▼                                                       │
│  ┌─────────────────┐                                              │
│  │  Plaintext      │  ← Single chunk, mlock'd                     │
│  │  Buffer         │                                              │
│  └────────┬────────┘                                              │
│           │                                                       │
│           ├────────────────────────────────────────┐              │
│           ▼                                        ▼              │
│  ┌─────────────────┐                    ┌─────────────────────┐   │
│  │  Media Decoder  │                    │  File Writer        │   │
│  │  (in-memory)    │                    │  (DISABLED for      │   │
│  └────────┬────────┘                    │   sensitive files)  │   │
│           │                             └─────────────────────┘   │
│           ▼                                                       │
│  ┌─────────────────┐                                              │
│  │  Render/Output  │                                              │
│  │  (display only) │                                              │
│  └─────────────────┘                                              │
│                                                                   │
└───────────────────────────────────────────────────────────────────┘
```

### 3.3 Buffer Management

**Constants**:
```rust
const SMALL_CHUNK_SIZE: usize = 64 * 1024;        // 64 KB (text)
const MEDIUM_CHUNK_SIZE: usize = 1024 * 1024;     // 1 MB (images, audio)
const LARGE_CHUNK_SIZE: usize = 4 * 1024 * 1024;  // 4 MB (video)
const MAX_PREFETCH_CHUNKS: usize = 2;
const PLAINTEXT_BUFFER_LIFETIME_MS: u64 = 100;    // Wipe after 100ms idle
```

**Memory Lifecycle**:
```rust
struct SecureBuffer {
    data: Vec<u8>,
    locked: bool,
}

impl SecureBuffer {
    fn new(size: usize) -> Result<Self> {
        let mut data = vec![0u8; size];
        
        // Platform-specific memory locking
        #[cfg(unix)]
        unsafe {
            libc::mlock(data.as_ptr() as *const libc::c_void, size);
        }
        
        Ok(Self { data, locked: true })
    }
}

impl Drop for SecureBuffer {
    fn drop(&mut self) {
        // Secure wipe before deallocation
        self.data.zeroize();
        
        #[cfg(unix)]
        unsafe {
            libc::munlock(self.data.as_ptr() as *const libc::c_void, self.data.len());
        }
    }
}
```

### 3.4 Seeking in Encrypted Media

**Challenge**: Random access requires knowing chunk boundaries

**Solution**: Chunk map in entry header
```rust
struct EntryChunkMap {
    chunk_offsets: Vec<u64>,   // File offset of each chunk
    chunk_sizes: Vec<u32>,     // Plaintext size of each chunk
}

fn seek_to_position(entry: &Entry, target_pos: u64) -> (usize, u64) {
    // Binary search for chunk containing target position
    let mut cumulative = 0u64;
    for (i, &size) in entry.chunk_map.chunk_sizes.iter().enumerate() {
        if cumulative + size as u64 > target_pos {
            return (i, target_pos - cumulative); // chunk_index, offset_within_chunk
        }
        cumulative += size as u64;
    }
    panic!("Position out of bounds");
}
```

### 3.5 Platform-Specific Considerations

| Platform | Disk Cache Concern | Mitigation |
|----------|-------------------|------------|
| Linux | Page cache | `O_DIRECT` flag; `posix_fadvise(DONTNEED)` |
| Windows | System cache | `FILE_FLAG_NO_BUFFERING`; explicit flush |
| macOS | Unified buffer cache | `F_NOCACHE` fcntl |
| Android | No control | Rely on small buffer + fast wipe |
| iOS | No control | Data Protection API; memory-only |
| Web | No disk access | N/A (always memory-only) |

---

## 4. OCR & Local Intelligence

### 4.1 Offline OCR Pipeline

**Selected Engine**: Tesseract 5.x (via `leptess` crate wrapper)

**Rationale**:
- Open source, well-audited
- Supports 100+ languages
- No network dependency
- Reasonable accuracy for printed text

**Alternatives Rejected**:

| Engine | Reason |
|--------|--------|
| Google Cloud Vision | Requires network |
| Apple Vision (iOS) | Platform-specific |
| Windows OCR | Platform-specific |
| PaddleOCR | Larger binary size; less Rust ecosystem support |

### 4.2 OCR Processing Flow

```
┌─────────────────────────────────────────────────────────────────┐
│                      OCR PROCESSING PIPELINE                    │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────────┐                                            │
│  │  Encrypted      │                                            │
│  │  Image Entry    │                                            │
│  └────────┬────────┘                                            │
│           │                                                     │
│           ▼                                                     │
│  ┌─────────────────┐                                            │
│  │  Stream Decrypt │  ← Decrypt to memory only                  │
│  │  (mlock buffer) │                                            │
│  └────────┬────────┘                                            │
│           │                                                     │
│           ▼                                                     │
│  ┌─────────────────┐                                            │
│  │  Image Decode   │  ← JPEG/PNG/WebP decode in memory          │
│  │  (no temp file) │                                            │
│  └────────┬────────┘                                            │
│           │                                                     │
│           ▼                                                     │
│  ┌─────────────────┐                                            │
│  │  Preprocessing  │  ← Deskew, binarize, denoise               │
│  │  (in-memory)    │                                            │
│  └────────┬────────┘                                            │
│           │                                                     │
│           ▼                                                     │
│  ┌─────────────────┐                                            │
│  │  Tesseract OCR  │  ← Process in memory                       │
│  │  (language: XX) │                                            │
│  └────────┬────────┘                                            │
│           │                                                     │
│           ▼                                                     │
│  ┌─────────────────┐                                            │
│  │  OCR Result     │                                            │
│  │  (plain text)   │                                            │
│  └────────┬────────┘                                            │
│           │                                                     │
│           ├───────────────────────┐                             │
│           ▼                       ▼                             │
│  ┌─────────────────┐    ┌─────────────────┐                     │
│  │  Encrypt &      │    │  Tokenize &     │                     │
│  │  Store as       │    │  Add to Search  │                     │
│  │  OCR Metadata   │    │  Index          │                     │
│  └─────────────────┘    └─────────────────┘                     │
│                                                                 │
│  ⚠️ All intermediate buffers wiped immediately after use         │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 4.3 OCR Metadata Storage

OCR results stored as separate encrypted entry linked to image:
```rust
struct OcrMetadata {
    source_entry_id: Uuid,
    language: String,          // ISO 639-1 code
    extracted_text: String,
    confidence: f32,           // 0.0 - 1.0
    bounding_boxes: Vec<TextRegion>,  // Optional: positions
    processed_at: DateTime<Utc>,
}

struct TextRegion {
    text: String,
    x: u32, y: u32, width: u32, height: u32,
    confidence: f32,
}
```

### 4.4 OCR Leakage Risks

| Risk | Mitigation | Residual |
|------|------------|----------|
| Temp file creation by Tesseract | Memory-only processing mode | Some builds may use temp files |
| Language detection leakage | User-specified language only | None |
| Processing time correlation | Background processing, batched | Timing side-channel possible |
| Model data exfiltration | Offline mode; no network | Model files are public |

### 4.5 Local Intelligence Roadmap (Future)

| Feature | Implementation | Security Consideration |
|---------|----------------|------------------------|
| On-device summarization | Local LLM (Llama, etc.) | Model size; memory usage |
| Smart tagging | Classification model | Training data privacy |
| Handwriting recognition | Specialized model | Accuracy vs. size |

**Principle**: Any "AI" feature must:
1. Run 100% offline
2. Use open-source models
3. Process in protected memory
4. Never persist intermediate states

---

## 5. Performance Specifications

### 5.1 Target Benchmarks

| Operation | Target | Constraint |
|-----------|--------|------------|
| Vault unlock (Argon2id) | 2-4 seconds | 256MB memory, 4 threads |
| Small note decrypt | < 10ms | Including MAC verification |
| 1MB chunk decrypt | < 20ms | XChaCha20-Poly1305 |
| Search (10K entries) | < 100ms | Encrypted index lookup |
| Video seek (4GB file) | < 500ms | To any position |
| OCR (A4 page, 300 DPI) | 2-5 seconds | Single language |

### 5.2 Memory Budget

| Component | Desktop | Mobile | Web |
|-----------|---------|--------|-----|
| Argon2id workspace | 256 MB | 64-128 MB | 64 MB |
| Decrypt buffer pool | 16 MB | 8 MB | 8 MB |
| Search index cache | 32 MB | 16 MB | 16 MB |
| OCR workspace | 256 MB | 128 MB | N/A |
| Total peak | ~600 MB | ~300 MB | ~100 MB |

### 5.3 Argon2id Parameters by Platform

| Platform | Memory (m) | Iterations (t) | Parallelism (p) | Unlock Time |
|----------|------------|----------------|-----------------|-------------|
| Desktop | 256 MB | 4 | 4 | ~3s |
| Mobile (high-end) | 128 MB | 4 | 2 | ~4s |
| Mobile (low-end) | 64 MB | 6 | 1 | ~5s |
| Web/WASM | 64 MB | 8 | 1 | ~6s |

**Adaptive Selection**: Probe device capabilities on first run; store selected parameters in vault header.
