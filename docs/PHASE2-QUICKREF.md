# Phase 2 Quick Reference

## Storage Layer Components

### Vault (`src/storage/vault.rs`)
```rust
// Create new vault
let vault = Vault::new(VaultFlags::DURESS_ENABLED)?;

// Open existing vault
let vault = Vault::open("path/to/vault.vpad")?;

// Save vault
vault.save("path/to/vault.vpad")?;

// Access header
let salt = vault.salt();
let has_duress = vault.has_duress_mode();
```

### Chunk Management (`src/storage/chunk.rs`)
```rust
// Encrypt data into chunks
let chunk = Chunk::encrypt(sequence_num, plaintext, &key)?;

// Decrypt chunk
let plaintext = chunk.decrypt(&key)?;

// Serialize/deserialize
let bytes = chunk.to_bytes();
let chunk = Chunk::from_bytes(sequence_num, &bytes)?;

// Chunk sizes
ChunkSize::Text    // 64 KB for text notes
ChunkSize::Media   // 1 MB for images/audio
ChunkSize::Large   // 4 MB for video/generic
```

### Catalog (`src/storage/catalog.rs`)
```rust
// Create catalog
let mut catalog = Catalog::new();

// Create entry
let entry = Entry::new("My Note".to_string(), EntryType::TextNote);
catalog.add_entry(entry);

// Search entries
catalog.build_search_index(&index_key);
let results = catalog.search("query text", &index_key);

// Tag operations
let tagged = catalog.get_entries_by_tag("important");

// Folder operations
let folder = Folder::new("Documents".to_string(), None);
catalog.add_folder(folder);
```

### Entry Operations (`src/storage/entry.rs`)
```rust
// Create entry manager
let manager = EntryManager::new(catalog, content_key);

// CRUD operations
let entry_id = manager.create_entry(name, entry_type, data)?;
let data = manager.read_entry(&entry_id)?;
manager.update_entry(&entry_id, new_data)?;
manager.delete_entry(&entry_id)?;

// List entries
let all_entries = manager.list_entries();
```

### Journal/WAL (`src/storage/journal.rs`)
```rust
// Create journal
let mut journal = Journal::new("vault.journal")?;

// Transaction
journal.begin()?;
journal.record(JournalOperation::Create { 
    entry_id, offset, size 
})?;
journal.commit()?;

// Or rollback
journal.rollback()?;

// Recovery
if journal.needs_recovery()? {
    let transactions = journal.recover()?;
    // Apply transactions...
    journal.clear()?;
}
```

## Entry Types

| Code | Type | Size Limit | Content Type |
|------|------|------------|--------------|
| 0x01 | TextNote | 10 MB | text/markdown |
| 0x02 | RichText | 5 MB | text/html |
| 0x03 | Image | 50 MB | image/* |
| 0x04 | Audio | 50 MB | audio/* |
| 0x05 | Video | 4 GB | video/* |
| 0x06 | Pdf | 100 MB | application/pdf |
| 0x07 | Generic | 4 GB | application/octet-stream |
| 0x08 | Folder | 0 | inode/directory |
| 0x09 | Contact | 5 MB | text/vcard |
| 0x0A | Credential | 1 MB | application/x-credential |
| 0x0B | Code | 10 MB | text/plain |
| 0x0C | Bookmark | 10 MB | text/uri-list |
| 0x0D | Task | 5 MB | text/x-todo |
| 0x0E | Event | 5 MB | text/calendar |
| 0x0F | VoiceMemo | 50 MB | audio/opus |
| 0x10 | Scan | 100 MB | image/scan |

## Vault File Format

```
Offset | Size | Field
-------|------|------
0      | 8    | Magic ("VOIDPAD\0")
8      | 2    | Version (u16)
10     | 2    | Flags (u16)
12     | 4    | Header size (u32)
16     | 32   | Salt (256 bits)
48     | 8    | Counter (u64)
56     | 64   | Signature (reserved)
120    | 8    | Extension offset (u64)
128    | 8    | Extension length (u64)
136+   | ...  | Reserved
```

## Vault Flags

```rust
VaultFlags::NONE                // 0x0000
VaultFlags::DURESS_ENABLED      // 0x0001
VaultFlags::COMPRESSION_ENABLED // 0x0002
VaultFlags::SIGNATURE_ENABLED   // 0x0004

// Usage
flags.contains(VaultFlags::DURESS_ENABLED)
flags.set(VaultFlags::COMPRESSION_ENABLED)
flags.clear(VaultFlags::DURESS_ENABLED)
```

## Chunk Format

```
Offset     | Size      | Field
-----------|-----------|------
0          | 24        | Nonce (XChaCha20)
24         | variable  | Ciphertext
24+len     | 16        | Auth tag (Poly1305)
```

## Error Handling

```rust
use voidpad_core::{Result, Error};

match operation() {
    Ok(result) => { /* success */ },
    Err(Error::InvalidVaultFormat(msg)) => { /* ... */ },
    Err(Error::EntryNotFound(id)) => { /* ... */ },
    Err(Error::EntryTooLarge { entry_type, size, limit }) => { /* ... */ },
    Err(Error::InvalidChunk(msg)) => { /* ... */ },
    Err(Error::InvalidJournal(msg)) => { /* ... */ },
    Err(Error::AuthenticationFailed) => { /* ... */ },
    // ... other errors
}
```

## Module Exports

```rust
use voidpad_core::storage::{
    // Main types
    Vault, VaultHeader, VaultFlags,
    Chunk, ChunkSize, ChunkConfig,
    Catalog, Entry, Folder, Tag, EntryType,
    EntryOperations,
    Journal, WriteAheadLog,
};
```

## Test Commands

```bash
# Test storage layer only
cargo test --lib storage

# Test all
cargo test --lib

# Build release
cargo build --release

# Run specific test
cargo test test_vault_header_roundtrip
```

## Performance Notes

- **Small entry (1 KB)**: ~1-2ms encryption
- **Medium entry (1 MB)**: ~10-15ms
- **Large entry (100 MB)**: ~1-2 seconds
- **Catalog search (10K entries)**: < 100ms target
- **Journal write**: ~1-2ms (includes fsync)

## Security Notes

- Each entry has unique encryption key (derived from content key + entry ID)
- Chunks are authenticated with Poly1305 MAC
- Sequence numbers in AAD prevent chunk reordering
- Blind search indexing uses HMAC tokens
- All sensitive fields zeroized on drop (where applicable)
- Monotonic counter prevents rollback attacks
- Journal provides crash recovery
