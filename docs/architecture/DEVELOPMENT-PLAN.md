# VoidPad Development Plan

Based on the comprehensive architecture documentation in [`docs/architecture`](docs/architecture), here is a detailed phased development plan.

---

## Executive Summary

**Total Duration**: 24 weeks (6 months)  
**Team Size**: 3-5 engineers recommended  
**Priority**: Security-first development with staged platform rollout

---

## Phase 1: Core Cryptographic Engine (Weeks 1-4)

### 1.1 Key Derivation & Management

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement Argon2id KDF with platform-specific parameters | 🔴 Critical | 3 days | None |
| Implement BLAKE3-KDF for sub-key derivation | 🔴 Critical | 2 days | Argon2id |
| Create key hierarchy (Master → Metadata/Content/Index keys) | 🔴 Critical | 3 days | BLAKE3-KDF |
| Implement `zeroize` integration for all key types | 🔴 Critical | 2 days | Key hierarchy |
| Implement `secrecy` wrappers for type-safe secrets | 🟡 High | 1 day | zeroize |

**Reference**: 01-security-architecture.md §1.3 - Key Derivation Specification

### 1.2 Symmetric Encryption

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement XChaCha20-Poly1305 encrypt/decrypt | 🔴 Critical | 2 days | None |
| Implement nonce generation (192-bit from OS CSPRNG) | 🔴 Critical | 1 day | None |
| Implement AAD construction for chunk authentication | 🔴 Critical | 2 days | XChaCha20 |
| Implement constant-time MAC verification | 🔴 Critical | 1 day | XChaCha20 |

**Reference**: 05-deliverables-summary.md §2.1 - Cryptographic Primitives

### 1.3 Secure Memory Handling

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Create `SecureBuffer` abstraction with platform dispatch | 🔴 Critical | 3 days | None |
| Implement Linux `mlock()` + `MADV_DONTDUMP` | 🔴 Critical | 2 days | SecureBuffer |
| Implement Windows `VirtualLock()` + `VirtualAlloc(MEM_COMMIT)` | 🔴 Critical | 2 days | SecureBuffer |
| Implement macOS `mlock()` + disable core dumps | 🔴 Critical | 2 days | SecureBuffer |
| Define and implement mlock failure policy (warn + continue) | 🟡 High | 1 day | Platform impls |

**Reference**: AUDIT-REPORT.md §SI-04 - mlock failure handling

### 1.4 Testing & Verification

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Unit tests for Argon2id (test vectors) | 🔴 Critical | 1 day | Argon2id |
| Unit tests for XChaCha20-Poly1305 (test vectors) | 🔴 Critical | 1 day | XChaCha20 |
| Fuzz testing for key derivation inputs | 🟡 High | 2 days | All crypto |
| Memory zeroing verification tests | 🟡 High | 1 day | SecureBuffer |

---

## Phase 2: Storage Layer (Weeks 5-8)

### 2.1 Vault File Format

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement vault header parser/writer (magic, version, flags) | 🔴 Critical | 2 days | Phase 1 |
| Implement salt storage (256-bit) | 🔴 Critical | 1 day | Header |
| Implement encrypted header extension structure | 🔴 Critical | 2 days | Header |
| Add entry magic numbers for catalog recovery | 🟡 High | 1 day | Header |
| Add monotonic counter field for rollback protection | 🟡 High | 1 day | Header |
| Reserve space for Ed25519 signature (v2 preparation) | 🟢 Medium | 0.5 days | Header |

**Reference**: 05-deliverables-summary.md §4.2 - Binary Format

### 2.2 Chunk Management

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement chunk structure (nonce + ciphertext + MAC) | 🔴 Critical | 2 days | XChaCha20 |
| Implement chunk sequence numbers in AAD | 🔴 Critical | 1 day | Chunk structure |
| Implement chunk size configuration per entry type | 🟡 High | 2 days | Chunk structure |
| Implement chunk read with streaming support | 🔴 Critical | 3 days | Chunk structure |
| Implement chunk write with atomic operations | 🔴 Critical | 3 days | Chunk structure |

**Chunk sizes per** 05-deliverables-summary.md §5.3:
- Text Notes: 64 KB
- Images/Audio: 1 MB
- Video/Generic: 4 MB

### 2.3 Catalog & Indexing

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement catalog structure (Entry, Folder, Tag) | 🔴 Critical | 3 days | Vault format |
| Implement `rkyv` zero-copy serialization | 🟡 High | 2 days | Catalog |
| Implement catalog encryption with MetadataKey | 🔴 Critical | 2 days | Catalog |
| Implement catalog rebuild from entry magic numbers | 🟡 High | 2 days | Entry magic |
| Implement blind indexing for search | 🟡 High | 3 days | IndexKey |

**Reference**: 02-data-architecture.md §2 - Storage & Indexing

### 2.4 Entry Operations

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement entry CRUD operations | 🔴 Critical | 3 days | Catalog |
| Implement per-entry key generation and wrapping | 🔴 Critical | 2 days | Key hierarchy |
| Implement entry type validation (0x01-0x10) | 🟡 High | 1 day | Entry CRUD |
| Implement entry size limits per type | 🟡 High | 1 day | Entry CRUD |

### 2.5 Crash Safety

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement journal/WAL for atomic writes | 🔴 Critical | 4 days | Chunk write |
| Implement recovery procedure from journal | 🔴 Critical | 2 days | Journal |
| Test crash recovery scenarios | 🟡 High | 2 days | Recovery |

---

## Phase 3: Platform Integration (Weeks 9-14)

### 3.1 FFI Layer Design

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Design public API surface (Facade layer) | 🔴 Critical | 3 days | Phase 2 |
| Implement session management (lock/unlock state) | 🔴 Critical | 2 days | API design |
| Implement error translation (internal → API errors) | 🟡 High | 2 days | API design |
| Implement input validation/sanitization | 🔴 Critical | 2 days | API design |

**Reference**: 05-deliverables-summary.md §1 - Facade Layer

### 3.2 Desktop (Tauri) - Tier 1

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Setup Tauri 2.x project structure | 🔴 Critical | 2 days | None |
| Generate C-FFI bindings with `cbindgen` | 🔴 Critical | 2 days | FFI Layer |
| Implement Tauri IPC commands | 🔴 Critical | 3 days | C-FFI |
| Implement file system access (vault open/save) | 🔴 Critical | 2 days | IPC |
| Implement platform-specific mlock wrappers | 🔴 Critical | 2 days | SecureBuffer |
| Setup SvelteKit frontend scaffold | 🟡 High | 2 days | Tauri shell |

**Reference**: 03-cross-platform-i18n.md §2.2 - Tauri Desktop Architecture

### 3.3 Mobile (Flutter) - Tier 1.5

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Setup Flutter 3.x project structure | 🔴 Critical | 2 days | None |
| Setup `flutter_rust_bridge` integration | 🔴 Critical | 3 days | FFI Layer |
| Build Rust as .so (Android) / .dylib (iOS) | 🔴 Critical | 2 days | flutter_rust_bridge |
| Implement app sandbox storage access | 🟡 High | 2 days | FFI integration |
| Implement reduced Argon2id parameters (64-128MB) | 🔴 Critical | 1 day | Argon2id |
| Document mobile memory protection limitations | 🟡 High | 1 day | Documentation |

**Reference**: ARCHITECTURE-FREEZE-v1.md §3.2 - Tier 1.5 Constraints

### 3.4 Web (WASM) - Tier 2

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Setup `wasm-pack` build pipeline | 🟡 High | 2 days | None |
| Generate WASM bindings with `wasm-bindgen` | 🟡 High | 2 days | wasm-pack |
| Implement reduced Argon2id (64MB, t=8, p=1) | 🔴 Critical | 1 day | Argon2id |
| Implement IndexedDB storage adapter | 🟡 High | 3 days | WASM bindings |
| Implement mandatory security warning dialog | 🔴 Critical | 1 day | UI |
| Disable features: duress mode, OCR, P2P, large files | 🔴 Critical | 1 day | Feature flags |
| Enforce 100MB file size limit | 🔴 Critical | 0.5 days | Validation |
| Implement best-effort key zeroing with documentation | 🟡 High | 1 day | Memory handling |

**Reference**: ARCHITECTURE-FREEZE-v1.md §3.3 - Tier 2 Degraded Support

**Mandatory Warning per** ARCHITECTURE-FREEZE-v1.md:
```
⚠️ WEB VERSION - REDUCED SECURITY
This version CANNOT protect your encryption keys from:
• Browser extensions
• Developer tools
• Browser memory inspection
```

---

## Phase 4: Features (Weeks 15-20)

### 4.1 Streaming Decryption

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement prefetch buffer pool (bounded memory) | 🔴 Critical | 3 days | Chunk read |
| Implement seekable decryption for media | 🔴 Critical | 3 days | Prefetch |
| Implement "zero-disk-landing" policy | 🔴 Critical | 2 days | Streaming |
| Implement memory-mapped playback for video | 🟡 High | 3 days | Seekable decrypt |

**Reference**: 02-data-architecture.md §3 - Streaming Decryption

### 4.2 Text Editor

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement Markdown editor component | 🔴 Critical | 4 days | Platform UI |
| Implement auto-save with encryption | 🟡 High | 2 days | Entry CRUD |
| Implement version history (encrypted diffs) | 🟢 Medium | 3 days | Auto-save |

### 4.3 Media Handling

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement image viewer with streaming decode | 🟡 High | 3 days | Streaming |
| Implement thumbnail generation (in-memory) | 🟡 High | 2 days | Image viewer |
| Implement audio player with seeking | 🟡 High | 3 days | Streaming |
| Implement video player with seeking | 🟡 High | 4 days | Streaming |
| Implement metadata stripping on import | 🔴 Critical | 2 days | Import |

### 4.4 Search

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement Unicode normalization (NFKC) | 🟡 High | 1 day | Search index |
| Implement CJK tokenization (`jieba-rs`, `lindera`) | 🟡 High | 3 days | Normalization |
| Implement encrypted search query execution | 🔴 Critical | 3 days | Blind index |
| Implement search result decryption | 🟡 High | 2 days | Query execution |

**Reference**: 03-cross-platform-i18n.md §1.2 - CJK Support Crates

### 4.5 OCR (Desktop/Mobile Only)

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Integrate `leptess` (Tesseract wrapper) | 🟡 High | 3 days | Image decode |
| Implement in-memory OCR pipeline (no temp files) | 🔴 Critical | 3 days | leptess |
| Implement OCR metadata encryption and storage | 🟡 High | 2 days | Entry CRUD |
| Implement language pack management | 🟢 Medium | 2 days | Tesseract |
| Make OCR optional to reduce binary size | 🟢 Medium | 1 day | Build config |

**Reference**: 02-data-architecture.md §4 - OCR Pipeline

### 4.6 Internationalization

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Setup `svelte-i18n` (Desktop/Web) | 🟡 High | 2 days | UI scaffold |
| Setup `flutter_localizations` (Mobile) | 🟡 High | 2 days | Flutter scaffold |
| Setup `fluent-rs` for Rust error messages | 🟢 Medium | 1 day | Core |
| Implement RTL layout support (Arabic, Hebrew) | 🟡 High | 3 days | UI framework |
| Create translation file structure | 🟡 High | 1 day | i18n setup |

**Reference**: 03-cross-platform-i18n.md §4 - i18n Architecture

---

## Phase 5: Security Hardening (Weeks 21-24)

### 5.1 Duress Mode (Desktop/Mobile Only)

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement duress password derivation (separate salt) | 🔴 Critical | 2 days | Key derivation |
| Implement duress region in vault format | 🔴 Critical | 3 days | Vault format |
| Define duress region sizing strategy | 🔴 Critical | 1 day | Design |
| Implement plausible deniability (indistinguishable from padding) | 🔴 Critical | 2 days | Region impl |
| Test duress mode isolation | 🔴 Critical | 2 days | All duress |

**Reference**: AUDIT-REPORT.md §UR-04 - Duress region sizing

### 5.2 P2P Sync (Desktop/Mobile Only)

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement mDNS device discovery | 🟡 High | 2 days | Platform network |
| Implement QR-based pairing | 🟡 High | 2 days | mDNS |
| Implement X25519 key agreement | 🔴 Critical | 2 days | Pairing |
| Implement password verification protocol (HMAC-based proof) | 🔴 Critical | 2 days | Key agreement |
| Implement delta sync (not full copy) | 🟡 High | 4 days | Sync protocol |
| Implement conflict resolution UI | 🟡 High | 2 days | Delta sync |

**Reference**: AUDIT-REPORT.md §UR-05 - P2P password verification

### 5.3 Additional Security Measures

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Implement clipboard auto-clear (30s) | 🟡 High | 1 day | Platform clipboard |
| Implement auto-lock (1-30 min configurable, 5 min fixed for Web) | 🟡 High | 2 days | Session mgmt |
| Implement failed password attempt tracking | 🟡 High | 2 days | Vault unlock |
| Define failed attempt counter storage location | 🔴 Critical | 1 day | Design |
| Implement progressive delay on failed attempts | 🟡 High | 1 day | Attempt tracking |

**Reference**: AUDIT-REPORT.md §UR-01 - Failed password counter

### 5.4 Audit Preparation

| Task | Priority | Estimate | Dependencies |
|------|----------|----------|--------------|
| Setup reproducible builds (pinned Rust 1.75.0) | 🔴 Critical | 2 days | Build system |
| Generate SHA256 checksums for binaries | 🟡 High | 1 day | Build |
| Prepare security audit documentation | 🔴 Critical | 3 days | All features |
| External penetration testing coordination | 🔴 Critical | 5 days | Audit docs |

**Reference**: 04-tradeoffs-and-reality.md §8 - Audit Preparation

---

## Dependency Graph

```
Phase 1 (Crypto)
    │
    ├─► Phase 2 (Storage)
    │       │
    │       └─► Phase 3 (Platforms)
    │               │
    │               ├─► Phase 4 (Features)
    │               │       │
    │               │       └─► Phase 5 (Hardening)
    │               │
    │               └─► Phase 5 (Duress/Sync)
    │
    └─► Phase 3 (FFI Design)
```

---

## Risk Mitigation Tasks

Based on AUDIT-REPORT.md, these issues must be addressed:

### High Risk (Must Fix Before Implementation)

| ID | Issue | Phase | Action |
|----|-------|-------|--------|
| CC-01 | Key derivation vs wrapping ambiguity | 1 | Use derivation; reserve header for future |
| CC-05 | Ed25519 not in file format | 2 | Add signature field OR defer to v2 |
| UR-01 | Failed password counter storage | 5 | Define storage in vault header |
| UR-04 | Duress region sizing | 5 | Define allocation strategy |
| UR-05 | P2P sync password verification | 5 | Define HMAC-based proof protocol |
| SI-04 | mlock failure handling | 1 | Define policy: warn + continue |
| PF-03 | Mobile no memory protection | 3 | Document limitation prominently |
| PF-08/13 | Web key exposure | 3 | Mandatory warning; short sessions |

### Medium Risk (Fix in Next Iteration)

| ID | Issue | Phase | Action |
|----|-------|-------|--------|
| CC-02 | Chunk size inconsistency | 2 | Standardize across docs |
| SI-01 | Web zeroing claims | 3 | Clarify as "best-effort" |
| PF-11 | Web file size limit | 3 | Enforce 100MB strictly |

---

## Quality Gates

### Phase Gate Criteria

| Phase | Gate Criteria |
|-------|---------------|
| Phase 1 | All crypto test vectors pass; fuzzing finds no crashes; memory zeroing verified |
| Phase 2 | Vault round-trip test passes; crash recovery verified; no data loss scenarios |
| Phase 3 | Platform builds succeed; FFI boundary tested; security warnings displayed |
| Phase 4 | Feature tests pass; performance targets met; accessibility verified |
| Phase 5 | Security audit completed; penetration test passed; reproducible builds verified |

### Performance Targets

From 02-data-architecture.md §5.1:

| Operation | Target |
|-----------|--------|
| Vault unlock (Argon2id) | 2-4 seconds |
| Small note decrypt | < 10ms |
| 1MB chunk decrypt | < 20ms |
| Search (10K entries) | < 100ms |
| Video seek (4GB file) | < 500ms |

---

## Team Allocation Recommendation

| Role | Phase 1-2 | Phase 3-4 | Phase 5 |
|------|-----------|-----------|---------|
| **Security Engineer** | Lead crypto impl | Review FFI boundaries | Lead audit prep |
| **Rust Engineer** | Core engine | Platform bindings | Duress/Sync |
| **Frontend Engineer** | - | Desktop/Web UI | UI polish |
| **Mobile Engineer** | - | Flutter integration | Mobile features |
| **QA Engineer** | Crypto testing | Integration testing | Pen testing coord |

---

## Documentation Deliverables

Per 04-tradeoffs-and-reality.md §6.2:

1. **In-app security information dialog** - Phase 3
2. **Website security page** - Phase 5
3. **README.md security section** - Phase 5
4. **API documentation** - Phase 3-4
5. **User guide** - Phase 4-5
