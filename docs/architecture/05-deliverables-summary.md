# VoidPad Deliverables Summary

**Version**: 1.0.0  
**Last Updated**: 2026-01-28

---

## 1. System Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────────────────────────────┐
│                                  VOIDPAD SYSTEM ARCHITECTURE                            │
└─────────────────────────────────────────────────────────────────────────────────────────┘

                                    ┌─────────────────────┐
                                    │    USER DEVICES     │
                                    └─────────────────────┘
                                              │
              ┌───────────────────────────────┼───────────────────────────────┐
              │                               │                               │
              ▼                               ▼                               ▼
┌─────────────────────────┐     ┌─────────────────────────┐     ┌─────────────────────────┐
│       DESKTOP           │     │        MOBILE           │     │          WEB            │
│   (Windows/macOS/Linux) │     │    (Android/iOS)        │     │   (Browser/WASM)        │
├─────────────────────────┤     ├─────────────────────────┤     ├─────────────────────────┤
│                         │     │                         │     │                         │
│  ┌───────────────────┐  │     │  ┌───────────────────┐  │     │  ┌───────────────────┐  │
│  │  Tauri Shell      │  │     │  │  Flutter App      │  │     │  │  SvelteKit PWA    │  │
│  │  (Rust + WebView) │  │     │  │  (Dart UI)        │  │     │  │  (JS + WASM)      │  │
│  └─────────┬─────────┘  │     │  └─────────┬─────────┘  │     │  └─────────┬─────────┘  │
│            │            │     │            │            │     │            │            │
│            │ IPC        │     │            │ FFI        │     │            │ JS Interop │
│            │            │     │            │            │     │            │            │
│  ┌─────────▼─────────┐  │     │  ┌─────────▼─────────┐  │     │  ┌─────────▼─────────┐  │
│  │  VoidPad Core     │  │     │  │  VoidPad Core     │  │     │  │  VoidPad Core     │  │
│  │  (Rust Native)    │  │     │  │  (Rust .so/.dylib)│  │     │  │  (Rust → WASM)    │  │
│  └─────────┬─────────┘  │     │  └─────────┬─────────┘  │     │  └─────────┬─────────┘  │
│            │            │     │            │            │     │            │            │
│  ┌─────────▼─────────┐  │     │  ┌─────────▼─────────┐  │     │  ┌─────────▼─────────┐  │
│  │  File System      │  │     │  │  App Sandbox      │  │     │  │  IndexedDB        │  │
│  │  (.vault files)   │  │     │  │  (.vault files)   │  │     │  │  (Blob storage)   │  │
│  └───────────────────┘  │     │  └───────────────────┘  │     │  └───────────────────┘  │
│                         │     │                         │     │                         │
│  Security Level: HIGH   │     │  Security Level: HIGH   │     │  Security Level: LOW    │
│  ✓ mlock memory         │     │  ✓ App isolation        │     │  ✗ No memory protection │
│  ✓ Full features        │     │  ✓ Biometric lock       │     │  ✗ Limited features     │
│  ✓ Unlimited file size  │     │  ⚠ 4GB file limit       │     │  ✗ 100MB file limit     │
│                         │     │                         │     │                         │
└─────────────────────────┘     └─────────────────────────┘     └─────────────────────────┘
              │                               │                               
              │                               │                               
              └───────────────┬───────────────┘                               
                              │                                               
                              ▼                                               
              ┌───────────────────────────────┐                               
              │      OPTIONAL: P2P SYNC       │                               
              │   (LAN only, E2E encrypted)   │                               
              ├───────────────────────────────┤                               
              │  • QR-based pairing           │                               
              │  • mDNS discovery             │                               
              │  • X25519 key agreement       │                               
              │  • Delta sync (not full copy) │                               
              │  • Conflict resolution UI     │                               
              └───────────────────────────────┘                               


┌─────────────────────────────────────────────────────────────────────────────────────────┐
│                              VOIDPAD CORE INTERNAL ARCHITECTURE                         │
├─────────────────────────────────────────────────────────────────────────────────────────┤
│                                                                                         │
│    ┌─────────────────────────────────────────────────────────────────────────────────┐  │
│    │                              PUBLIC API LAYER                                    │  │
│    │  ┌───────────────┐    ┌───────────────┐    ┌───────────────┐                    │  │
│    │  │   C-FFI       │    │   WASM        │    │   Dart FFI    │                    │  │
│    │  │   (cbindgen)  │    │   (wasm-bindgen)   │   (flutter_rust_bridge)            │  │
│    │  └───────────────┘    └───────────────┘    └───────────────┘                    │  │
│    └─────────────────────────────────────────────────────────────────────────────────┘  │
│                                          │                                              │
│                                          ▼                                              │
│    ┌─────────────────────────────────────────────────────────────────────────────────┐  │
│    │                              FACADE LAYER                                        │  │
│    │  • Session Management (vault lock/unlock state)                                  │  │
│    │  • Operation Coordination (async task management)                                │  │
│    │  • Error Translation (internal → API errors)                                     │  │
│    │  • Input Validation (sanitization before crypto)                                 │  │
│    └─────────────────────────────────────────────────────────────────────────────────┘  │
│                                          │                                              │
│              ┌───────────────────────────┼───────────────────────────┐                  │
│              │                           │                           │                  │
│              ▼                           ▼                           ▼                  │
│    ┌─────────────────┐         ┌─────────────────┐         ┌─────────────────┐         │
│    │     CRYPTO      │         │     STORAGE     │         │     SEARCH      │         │
│    ├─────────────────┤         ├─────────────────┤         ├─────────────────┤         │
│    │ XChaCha20-Poly  │         │ Vault I/O       │         │ Blind Index     │         │
│    │ Argon2id KDF    │         │ Chunk Manager   │         │ Tokenizer       │         │
│    │ BLAKE3 Hash     │         │ Journal/WAL     │         │ CJK Support     │         │
│    │ X25519 (sync)   │         │ Recovery        │         │ Query Engine    │         │
│    │ Ed25519 (sig)   │         │                 │         │                 │         │
│    └─────────────────┘         └─────────────────┘         └─────────────────┘         │
│              │                           │                           │                  │
│              │                           │                           │                  │
│              ▼                           ▼                           ▼                  │
│    ┌─────────────────┐         ┌─────────────────┐         ┌─────────────────┐         │
│    │    STREAMING    │         │       OCR       │         │      MEDIA      │         │
│    ├─────────────────┤         ├─────────────────┤         ├─────────────────┤         │
│    │ Prefetch Buffer │         │ Tesseract 5.x   │         │ Image Decode    │         │
│    │ Secure Buffers  │         │ Language Packs  │         │ Thumbnail Gen   │         │
│    │ Seek Support    │         │ Memory Pipeline │         │ Metadata Strip  │         │
│    │ Zero-Disk-Land  │         │                 │         │                 │         │
│    └─────────────────┘         └─────────────────┘         └─────────────────┘         │
│                                          │                                              │
│                                          ▼                                              │
│    ┌─────────────────────────────────────────────────────────────────────────────────┐  │
│    │                          PLATFORM ABSTRACTION                                    │  │
│    │  ┌───────────┐  ┌───────────┐  ┌───────────┐  ┌───────────┐  ┌───────────┐     │  │
│    │  │  Linux    │  │  Windows  │  │  macOS    │  │  Android  │  │  WASM     │     │  │
│    │  │  mlock    │  │  VirtLock │  │  mlock    │  │  (none)   │  │  (none)   │     │  │
│    │  │  getrandom│  │  BCrypt   │  │  SecRand  │  │  SecRand  │  │  getCrypt │     │  │
│    │  │  O_DIRECT │  │  NO_BUFF  │  │  F_NOCACHE│  │  N/A      │  │  N/A      │     │  │
│    │  └───────────┘  └───────────┘  └───────────┘  └───────────┘  └───────────┘     │  │
│    └─────────────────────────────────────────────────────────────────────────────────┘  │
│                                                                                         │
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Cryptographic & Technology Stack Summary

### 2.1 Cryptographic Primitives

| Component | Algorithm | Implementation | Security Level |
|-----------|-----------|----------------|----------------|
| **Symmetric Encryption** | XChaCha20-Poly1305 | `chacha20poly1305` crate | 256-bit |
| **Key Derivation** | Argon2id | `argon2` crate | Configurable (256MB default) |
| **Hashing** | BLAKE3 | `blake3` crate | 256-bit |
| **Key Agreement** | X25519 | `x25519-dalek` crate | ~128-bit |
| **Digital Signatures** | Ed25519 | `ed25519-dalek` crate | ~128-bit |
| **Random Generation** | OS CSPRNG | `getrandom` crate | Platform dependent |

### 2.2 Key Hierarchy Summary

```
Password (user input)
    │
    ├─[Argon2id]─► Master Key (256-bit, never stored)
    │                   │
    │                   ├─[BLAKE3-KDF]─► Metadata Key
    │                   │
    │                   ├─[BLAKE3-KDF]─► Content Key
    │                   │                     │
    │                   │                     └─[wraps]─► Entry Keys (per-entry)
    │                   │
    │                   └─[BLAKE3-KDF]─► Index Key
    │
    └─[Argon2id + duress salt]─► Duress Master Key (optional)
```

### 2.3 Technology Stack

| Layer | Desktop | Mobile | Web |
|-------|---------|--------|-----|
| **UI Framework** | Tauri 2.x + SvelteKit | Flutter 3.x | SvelteKit |
| **Core Runtime** | Rust (native) | Rust (FFI .so/.dylib) | Rust (WASM) |
| **FFI Bridge** | Tauri IPC | flutter_rust_bridge | wasm-bindgen |
| **Storage** | File system | App sandbox | IndexedDB |
| **Build Tool** | Cargo + Tauri CLI | Cargo + Flutter | Cargo + wasm-pack |

### 2.4 Dependency Summary

**Core Crates (Security-Critical)**:
- `chacha20poly1305 = "0.10"`
- `argon2 = "0.5"`
- `blake3 = "1.5"`
- `x25519-dalek = "2.0"`
- `ed25519-dalek = "2.0"`
- `getrandom = "0.2"`
- `zeroize = "1.7"`
- `secrecy = "0.8"`

**Platform Crates**:
- `tokio = "1.35"` (async runtime)
- `rkyv = "0.7"` (serialization)
- `uuid = "1.6"` (identifiers)

**OCR (Optional)**:
- `leptess = "0.14"` (Tesseract wrapper)
- `image = "0.24"` (image decoding)

**Internationalization**:
- `jieba-rs = "0.6"` (Chinese tokenization)
- `lindera = "0.24"` (Japanese tokenization)
- `unicode-normalization = "0.1"`

---

## 3. Threat Matrix

### 3.1 Threat-Mitigation-Risk Matrix

| ID | Threat | Attacker | Mitigation | Residual Risk | Platform |
|----|--------|----------|------------|---------------|----------|
| T-01 | Offline brute-force | Disk access | Argon2id 256MB/4iter | GPU clusters (~months) | All |
| T-02 | Ciphertext analysis | Disk access | XChaCha20-Poly1305 | None (semantic security) | All |
| T-03 | Data tampering | Disk access | Poly1305 MAC | None | All |
| T-04 | Replay/reorder | Disk access | Nonce + sequence AAD | None | All |
| T-05 | Key from disk | Forensics | Key never stored | SSD wear-leveling | Desktop/Mobile |
| T-06 | Key from memory | Malware | mlock + zeroize | OS may ignore mlock | Desktop |
| T-07 | Key from memory | Cold boot | Short key lifetime | ~5 min exposure window | Desktop |
| T-08 | Clipboard sniff | Malware | 30s auto-clear | Clipboard managers | Desktop |
| T-09 | Screen capture | Malware | None | Full exposure | All |
| T-10 | Keylogging | Malware | None | Full exposure | All |
| T-11 | Browser extension | Extension | Warnings only | Full exposure | Web |
| T-12 | DevTools inspect | User/attacker | Warnings only | Full exposure | Web |
| T-13 | JS GC key leak | Browser | Manual zeroing | GC timing unknown | Web |
| T-14 | Physical coercion | Human | Duress password | Determined adversary | Desktop/Mobile |
| T-15 | Swap/hibernation | Forensics | mlock; user config | User must configure | Desktop |
| T-16 | Core dump | Forensics | MADV_DONTDUMP | User must configure | Linux |
| T-17 | Sync MITM | Network | X25519 + QR pairing | None | Desktop/Mobile |
| T-18 | Rogue sync device | Paired device | Password required | Full trust post-pair | Desktop/Mobile |

### 3.2 Platform Security Levels

| Platform | Memory Protection | Storage Protection | Overall |
|----------|-------------------|-------------------|---------|
| Linux | ★★★★☆ (mlock works) | ★★★☆☆ (SSD limits) | **HIGH** |
| Windows | ★★★☆☆ (VirtualLock limited) | ★★★☆☆ (SSD limits) | **HIGH** |
| macOS | ★★★★☆ (mlock works) | ★★★☆☆ (SSD limits) | **HIGH** |
| iOS | ★★★☆☆ (limited control) | ★★★★☆ (data protection) | **HIGH** |
| Android | ★★☆☆☆ (no mlock) | ★★★☆☆ (app sandbox) | **MEDIUM-HIGH** |
| Web | ★☆☆☆☆ (none) | ★★☆☆☆ (IndexedDB) | **LOW** |

---

## 4. Vault File Format Specification

### 4.1 File Extension & MIME Type

- **Extension**: `.vault`
- **MIME Type**: `application/x-voidpad-vault`
- **Magic Number**: `VOIDPAD\x00` (8 bytes)

### 4.2 Binary Format (Little-Endian)

```
VAULT FILE FORMAT v1
====================

Offset    Size    Field                   Description
──────────────────────────────────────────────────────────────────
HEADER (256 bytes)
0x0000    8       magic                   "VOIDPAD\x00"
0x0008    4       version                 u32: Format version (1)
0x000C    8       flags                   u64: Feature flags
0x0014    32      primary_salt            Primary Argon2id salt
0x0034    32      duress_salt             Duress Argon2id salt (or random)
0x0054    4       argon_m                 u32: Argon2id memory (KB)
0x0058    4       argon_t                 u32: Argon2id iterations
0x005C    4       argon_p                 u32: Argon2id parallelism
0x0060    24      header_nonce            Nonce for header extension
0x0078    96      encrypted_header_ext    Encrypted: wrapped keys, timestamps
0x00D8    16      header_mac              Poly1305 MAC of header
0x00E8    24      reserved                Reserved for future use

CATALOG (variable)
0x0100    24      catalog_nonce           Nonce for catalog
0x0118    8       catalog_length          u64: Encrypted catalog size
0x0120    var     encrypted_catalog       Entry index, folders, tags
var       16      catalog_mac             Poly1305 MAC

ENTRIES (variable, sequential)
For each entry:
+0x00     16      entry_id                UUID
+0x10     1       entry_type              Entry type enum
+0x11     4       chunk_count             u32: Number of chunks
+0x15     8       total_size              u64: Original data size
+0x1D     24      entry_key_nonce         Nonce for key wrapping
+0x35     48      wrapped_entry_key       Entry key + MAC
+0x65     var     chunks[]                Sequential encrypted chunks

For each chunk:
+0x00     4       chunk_index             u32: Sequence number
+0x04     4       chunk_size              u32: Plaintext size
+0x08     24      chunk_nonce             Nonce
+0x20     var     encrypted_data          Ciphertext
+var      16      chunk_mac               Poly1305 MAC

SEARCH INDEX (optional)
var       24      index_nonce             Nonce for index
var       8       index_length            u64: Encrypted index size
var       var     encrypted_index         Blind index data
var       16      index_mac               Poly1305 MAC

DURESS REGION (optional, if duress enabled)
(Same structure as primary, indistinguishable)

PADDING
var       var     random_padding          Random bytes to obscure size
```

### 4.3 Feature Flags

```rust
bitflags! {
    pub struct VaultFlags: u64 {
        const DURESS_ENABLED     = 0b00000001;
        const SEARCH_INDEX       = 0b00000010;
        const COMPRESSION        = 0b00000100;  // Reserved, not implemented
        const LARGE_FILES        = 0b00001000;  // >4GB file support
        const OCR_METADATA       = 0b00010000;
        const SYNC_ENABLED       = 0b00100000;
        // Bits 6-63 reserved
    }
}
```

### 4.4 Entry Types

```rust
#[repr(u8)]
pub enum EntryType {
    TextNote    = 0x01,
    RichText    = 0x02,
    Image       = 0x03,
    Audio       = 0x04,
    Video       = 0x05,
    PDF         = 0x06,
    GenericFile = 0x07,
    // 0x08 - 0x0F reserved
    OcrMetadata = 0x10,
    // 0x11 - 0xFF reserved
}
```

### 4.5 Encrypted Header Extension Structure

```rust
// Decrypted contents of encrypted_header_ext (96 bytes)
struct HeaderExtension {
    metadata_key_wrapped: [u8; 48],  // MetadataKey + MAC
    content_key_wrapped: [u8; 48],   // ContentKey + MAC (unused 48 bytes in v1)
    // Note: In v1, ContentKey and IndexKey derived via BLAKE3-KDF from MasterKey
    // Wrapped keys here for future key rotation without re-deriving
}
```

### 4.6 Catalog Structure (Decrypted)

```rust
struct Catalog {
    vault_id: Uuid,
    created_at: i64,          // Unix timestamp
    modified_at: i64,
    entry_count: u64,
    entries: Vec<CatalogEntry>,
    folders: Vec<Folder>,
    tags: Vec<Tag>,
}

struct CatalogEntry {
    entry_id: Uuid,
    entry_type: EntryType,
    name: String,             // Encrypted name
    folder_id: Option<Uuid>,
    tag_ids: Vec<Uuid>,
    created_at: i64,
    modified_at: i64,
    file_offset: u64,         // Offset in .vault file
    encrypted_size: u64,      // Size on disk
    original_size: u64,       // Plaintext size
    mime_type: Option<String>,
    has_ocr: bool,
}

struct Folder {
    folder_id: Uuid,
    name: String,
    parent_id: Option<Uuid>,
}

struct Tag {
    tag_id: Uuid,
    name: String,
    color: Option<u32>,       // RGB
}
```

---

## 5. Quick Reference Card

### 5.1 Security Guarantees by Platform

```
┌──────────────────────────────────────────────────────────────────┐
│                    SECURITY QUICK REFERENCE                      │
├──────────────┬─────────────┬─────────────┬─────────────┬─────────┤
│   Feature    │   Desktop   │   Mobile    │     Web     │ Notes   │
├──────────────┼─────────────┼─────────────┼─────────────┼─────────┤
│ Encryption   │     ✓       │     ✓       │     ✓       │ Same    │
│ Key in RAM   │   mlock'd   │   Limited   │   EXPOSED   │ ⚠ Web   │
│ Duress Mode  │     ✓       │     ✓       │     ✗       │         │
│ OCR          │     ✓       │     ✓       │     ✗       │         │
│ Large Files  │  Unlimited  │    4GB      │   100MB     │         │
│ Clipboard    │  Auto-clear │  Auto-clear │     ✗       │         │
│ P2P Sync     │     ✓       │     ✓       │     ✗       │         │
│ Auto-lock    │  1-30 min   │  1-30 min   │   5 min     │ Fixed   │
└──────────────┴─────────────┴─────────────┴─────────────┴─────────┘
```

### 5.2 Argon2id Parameters

```
┌────────────────────────────────────────────────────────┐
│              ARGON2ID CONFIGURATION                    │
├───────────────┬────────┬────────┬────────┬─────────────┤
│   Platform    │  m(MB) │  t     │  p     │ Time (est.) │
├───────────────┼────────┼────────┼────────┼─────────────┤
│ Desktop       │  256   │  4     │  4     │   ~3s       │
│ Mobile (high) │  128   │  4     │  2     │   ~4s       │
│ Mobile (low)  │   64   │  6     │  1     │   ~5s       │
│ Web/WASM      │   64   │  8     │  1     │   ~6s       │
└───────────────┴────────┴────────┴────────┴─────────────┘
```

### 5.3 Chunk Sizes

```
┌────────────────────────────────────────────────────────┐
│                   CHUNK CONFIGURATION                  │
├───────────────────┬───────────┬────────────────────────┤
│   Content Type    │   Size    │   Rationale            │
├───────────────────┼───────────┼────────────────────────┤
│ Text Notes        │   64 KB   │ Low overhead           │
│ Images            │    1 MB   │ Balance access/overhead│
│ Audio             │    1 MB   │ Streaming friendly     │
│ Video             │    4 MB   │ Reduce header overhead │
│ Generic Files     │    4 MB   │ Default for large files│
└───────────────────┴───────────┴────────────────────────┘
```

---

## 6. Implementation Checklist

### 6.1 Phase 1: Core Crypto (Weeks 1-4)

- [ ] Implement Argon2id key derivation
- [ ] Implement XChaCha20-Poly1305 encryption/decryption
- [ ] Implement key hierarchy (Master → sub-keys)
- [ ] Implement secure memory handling (zeroize, mlock)
- [ ] Write vault header read/write
- [ ] Write catalog serialization
- [ ] Unit tests for all crypto operations
- [ ] Fuzz testing for parsers

### 6.2 Phase 2: Storage Layer (Weeks 5-8)

- [ ] Implement chunk read/write
- [ ] Implement entry create/read/update/delete
- [ ] Implement streaming decryption
- [ ] Implement journal/WAL for crash safety
- [ ] Implement search index (blind indexing)
- [ ] Implement catalog rebuild from entries

### 6.3 Phase 3: Platform Integration (Weeks 9-14)

- [ ] Tauri desktop app shell
- [ ] Flutter mobile app shell
- [ ] WASM build pipeline
- [ ] FFI bindings (C, Dart, WASM)
- [ ] Platform-specific memory protection
- [ ] Platform-specific secure storage

### 6.4 Phase 4: Features (Weeks 15-20)

- [ ] Text editor (Markdown)
- [ ] File import/export
- [ ] Image viewer (streaming)
- [ ] Audio/video player (streaming)
- [ ] OCR integration (desktop/mobile)
- [ ] Search UI
- [ ] i18n framework
- [ ] RTL support

### 6.5 Phase 5: Security Hardening (Weeks 21-24)

- [ ] Duress mode implementation
- [ ] P2P sync implementation
- [ ] Security audit preparation
- [ ] Penetration testing
- [ ] Documentation finalization
- [ ] Reproducible build verification

---

*End of Deliverables Document*
