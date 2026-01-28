# VoidPad v1.0 Architecture Freeze Decisions

**Document Status**: FROZEN  
**Effective Date**: 2026-01-28  
**Review Required For Changes**: Security Lead + Principal Engineer sign-off

---

## Purpose

This document establishes **binding architectural constraints** for VoidPad v1.0. All items listed here are considered frozen and require formal change control process to modify.

---

## 1. Frozen Module Interfaces

### 1.1 Cryptographic Core Interface

| Interface | Status | Reason |
|-----------|--------|--------|
| `vault_derive_master_key(password, salt, params) → MasterKey` | 🔒 **FROZEN** | Cryptographic foundation; changes break all existing vaults |
| `vault_derive_subkey(master_key, context) → SubKey` | 🔒 **FROZEN** | Key hierarchy must be deterministic for vault compatibility |
| `encrypt_chunk(key, nonce, plaintext, aad) → ciphertext` | 🔒 **FROZEN** | Core encryption primitive; XChaCha20-Poly1305 with AAD |
| `decrypt_chunk(key, nonce, ciphertext, aad) → plaintext` | 🔒 **FROZEN** | Must match encrypt_chunk exactly |
| `generate_nonce() → [u8; 24]` | 🔒 **FROZEN** | 192-bit random nonce; no counter-based alternatives |

**Decision**: These 5 cryptographic interfaces are **immutable in v1.x**. Any change would require vault migration tooling and constitutes a breaking change.

**Rationale**:
1. Cryptographic primitives cannot be "patched" without re-encryption
2. Users cannot recover data if interface changes silently
3. Security audits are invalidated by cryptographic changes

---

### 1.2 Vault File Format Interface

| Component | Status | Reason |
|-----------|--------|--------|
| Header structure (256 bytes) | 🔒 **FROZEN** | Binary compatibility; offsets are fixed |
| Magic number `VOIDPAD\x00` | 🔒 **FROZEN** | File identification |
| Argon2id parameter encoding | 🔒 **FROZEN** | KDF parameters stored in header |
| Chunk header structure (40 bytes) | 🔒 **FROZEN** | Streaming decryption depends on fixed layout |
| Entry header structure (64 bytes) | 🔒 **FROZEN** | Per-entry metadata format |

**Decision**: Vault file format v1 is **binary-frozen**. New features must use reserved fields or feature flags.

**Rationale**:
1. Users must be able to open vaults created on day 1 with any v1.x release
2. No silent data loss from format incompatibility
3. Forward compatibility via feature flags, not format changes

---

### 1.3 FFI Boundary Interfaces

| Interface | Status | Reason |
|-----------|--------|--------|
| `core_init() → Result<CoreHandle>` | 🔒 **FROZEN** | Initialization contract for all platforms |
| `vault_open(path, password) → Result<VaultHandle>` | 🔒 **FROZEN** | Primary vault access point |
| `vault_close(handle) → Result<()>` | 🔒 **FROZEN** | Resource cleanup contract |
| `entry_read(vault, entry_id) → Result<Stream>` | 🔒 **FROZEN** | Streaming read interface |
| `entry_write(vault, entry_type, data) → Result<EntryId>` | 🔒 **FROZEN** | Entry creation contract |
| Error enum variants (first 32) | 🔒 **FROZEN** | UI error handling depends on stable codes |

**Decision**: Core FFI surface (15 primary functions) is **API-frozen**. New functionality added via new functions, not changes to existing signatures.

**Rationale**:
1. Three separate UI codebases (Tauri, Flutter, Web) depend on stable FFI
2. Breaking FFI changes require synchronized releases across all platforms
3. Semantic versioning: v1.x guarantees backward compatibility

---

### 1.4 Interfaces Explicitly NOT Frozen

| Interface | Status | Reason |
|-----------|--------|--------|
| Search index internal format | 🔓 **Mutable** | Can rebuild from entries; no compatibility requirement |
| OCR metadata structure | 🔓 **Mutable** | Regeneratable; tied to Tesseract version |
| P2P sync protocol | 🔓 **Mutable** | Experimental feature; may change between minor versions |
| UI component APIs | 🔓 **Mutable** | Internal to each platform |
| Thumbnail cache format | 🔓 **Mutable** | Regeneratable from source images |

**Decision**: These interfaces may change in any v1.x release without migration tooling.

**Rationale**:
1. All are regeneratable from primary encrypted data
2. No user data loss if format changes
3. Allows optimization without breaking compatibility

---

## 2. Non-Negotiable Security Assumptions

### 2.1 Trust Boundaries

| Assumption | Status | Implication |
|------------|--------|-------------|
| **OS kernel is trusted** | 🛡️ **NON-NEGOTIABLE** | We do not defend against kernel-level compromise |
| **Hardware is trusted** | 🛡️ **NON-NEGOTIABLE** | No protection against CPU backdoors, DMA attacks |
| **Compiler/toolchain is trusted** | 🛡️ **NON-NEGOTIABLE** | Reproducible builds are best-effort, not security guarantee |
| **User's password is strong** | 🛡️ **NON-NEGOTIABLE** | We enforce 12-char minimum but cannot prevent weak passwords |
| **Cryptographic primitives are secure** | 🛡️ **NON-NEGOTIABLE** | XChaCha20, Argon2id, BLAKE3 assumed computationally secure |

**Decision**: VoidPad v1.0 operates within these trust boundaries. Features requiring broader trust (e.g., hardware enclaves) are out of scope.

**Rationale**:
1. Application-level software cannot defend against lower-level compromise
2. Claiming otherwise would be security theater
3. Clear boundaries allow accurate user expectations

---

### 2.2 Cryptographic Non-Negotiables

| Requirement | Status | Specification |
|-------------|--------|---------------|
| **Minimum key size** | 🛡️ **NON-NEGOTIABLE** | 256 bits for symmetric keys |
| **KDF memory hardness** | 🛡️ **NON-NEGOTIABLE** | Argon2id with ≥64MB memory (platform minimum) |
| **Authenticated encryption** | 🛡️ **NON-NEGOTIABLE** | All ciphertext includes MAC; no unauthenticated modes |
| **Random nonce generation** | 🛡️ **NON-NEGOTIABLE** | OS CSPRNG only; no fallback to weak RNG |
| **Constant-time comparison** | 🛡️ **NON-NEGOTIABLE** | All secret comparisons use constant-time primitives |
| **Zeroization on drop** | 🛡️ **NON-NEGOTIABLE** | All key material implements `ZeroizeOnDrop` |

**Decision**: These cryptographic properties are **invariants**. Code that violates them is a security bug, not a feature.

**Rationale**:
1. Cryptographic security is binary; "mostly secure" is insecure
2. These are minimum requirements for credible encryption software
3. Audit scope is defined by these invariants

---

### 2.3 Data Protection Non-Negotiables

| Requirement | Status | Specification |
|-------------|--------|---------------|
| **Keys never written to disk** | 🛡️ **NON-NEGOTIABLE** | MasterKey, SubKeys exist only in memory |
| **No telemetry/analytics** | 🛡️ **NON-NEGOTIABLE** | Zero external network connections |
| **No automatic updates** | 🛡️ **NON-NEGOTIABLE** | Updates require explicit user action |
| **No key escrow** | 🛡️ **NON-NEGOTIABLE** | Lost password = lost data (by design) |
| **Encryption before storage** | 🛡️ **NON-NEGOTIABLE** | Plaintext never touches persistent storage |

**Decision**: These data protection properties define VoidPad's security model. Violating them changes the threat model fundamentally.

**Rationale**:
1. "Local-first, offline-only" is a product-defining constraint
2. Users choose VoidPad specifically for these guarantees
3. Any network connectivity is a potential exfiltration vector

---

## 3. Platform Tier Classification

### 3.1 Tier 1: Full Support (Desktop)

| Platform | Status | Security Level | Feature Set |
|----------|--------|----------------|-------------|
| **Windows 10/11 (x64)** | 🥇 **Tier 1** | HIGH | 100% features |
| **macOS 12+ (ARM64/x64)** | 🥇 **Tier 1** | HIGH | 100% features |
| **Linux (x64, glibc 2.31+)** | 🥇 **Tier 1** | HIGH | 100% features |

**Guarantees**:
- Full memory protection (mlock/VirtualLock)
- All cryptographic features
- Unlimited file sizes
- Duress mode
- OCR
- P2P sync
- Priority bug fixes

**Decision**: Desktop platforms receive full engineering investment and security guarantees.

---

### 3.2 Tier 1.5: Full Support with Constraints (Mobile)

| Platform | Status | Security Level | Feature Set |
|----------|--------|----------------|-------------|
| **Android 10+ (ARM64)** | 🥈 **Tier 1.5** | MEDIUM-HIGH | 95% features |
| **iOS 14+ (ARM64)** | 🥈 **Tier 1.5** | MEDIUM-HIGH | 95% features |

**Constraints Accepted**:
- No mlock equivalent → memory protection is best-effort
- 4GB file size limit → memory constraints
- Argon2id reduced to 64-128MB → device capabilities vary
- Background processing limited → OS restrictions

**Missing Features (vs Desktop)**:
- Global hotkeys
- System tray
- Unlimited file sizes

**Decision**: Mobile platforms are production-ready but with documented security limitations.

**Rationale**:
1. Mobile OS architecture prevents true memory protection
2. Users accept mobile security tradeoffs in other apps
3. Encryption at rest still provides significant protection

---

### 3.3 Tier 2: Degraded Support (Web/WASM)

| Platform | Status | Security Level | Feature Set |
|----------|--------|----------------|-------------|
| **Web (Chrome 100+)** | 🥉 **Tier 2** | LOW | 60% features |
| **Web (Firefox 100+)** | 🥉 **Tier 2** | LOW | 60% features |
| **Web (Safari 15+)** | 🥉 **Tier 2** | LOW | 60% features |

**Explicit Downgrades**:

| Downgrade | Reason | User Impact |
|-----------|--------|-------------|
| **No memory protection** | Browser provides no mlock | Keys exposed to extensions, DevTools |
| **No duress mode** | Trivially inspectable | Feature disabled entirely |
| **No OCR** | Binary size, memory | Feature disabled entirely |
| **No P2P sync** | No raw TCP in browser | Feature disabled entirely |
| **No streaming decryption** | No file system | Full file must fit in memory |
| **100MB file limit** | Memory + IndexedDB | Large files rejected |
| **Fixed 5-min auto-lock** | Cannot detect tab focus | Not configurable |
| **No clipboard control** | Browser API limitations | No auto-clear |
| **No secure deletion** | Browser controls storage | IndexedDB at browser's mercy |

**Decision**: Web platform is **explicitly second-class**. It exists for accessibility, not security.

**Rationale**:
1. Browser security model fundamentally incompatible with secure key management
2. Honest degradation is better than false security claims
3. Users needing security should use desktop/mobile apps
4. Web version serves users who only have browser access (work machines, etc.)

**Mandatory User Disclosure**:
```
┌─────────────────────────────────────────────────────────────────┐
│  ⚠️ WEB VERSION - REDUCED SECURITY                             │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  This version CANNOT protect your encryption keys from:        │
│  • Browser extensions                                           │
│  • Developer tools                                              │
│  • Browser memory inspection                                    │
│                                                                 │
│  For sensitive data, use the desktop or mobile application.    │
│                                                                 │
│  [I Accept the Risks]              [Download Desktop App]       │
└─────────────────────────────────────────────────────────────────┘
```

**Decision**: This warning is **mandatory** and **non-dismissable** on first use.

---

### 3.4 Tier 3: Unsupported

| Platform | Status | Reason |
|----------|--------|--------|
| Windows 7/8.x | ❌ **Unsupported** | EOL; no security updates |
| macOS < 12 | ❌ **Unsupported** | Missing required APIs |
| Android < 10 | ❌ **Unsupported** | Insufficient crypto APIs |
| iOS < 14 | ❌ **Unsupported** | Same as Android |
| 32-bit systems | ❌ **Unsupported** | Argon2id memory requirements |
| Linux (musl) | ❌ **Unsupported** | Not tested; may work |
| ChromeOS | ❌ **Unsupported** | Use Web version or Linux container |

**Decision**: No engineering effort allocated. Issues from these platforms will be closed as "won't fix".

---

## 4. Features Explicitly Excluded from v1.0

### 4.1 Excluded: Security Features

| Feature | Status | Reason | Future Consideration |
|---------|--------|--------|---------------------|
| **Post-quantum cryptography** | ❌ **v1 EXCLUDED** | NIST standardization incomplete; algorithm churn | v2+ when standards finalize |
| **Hardware key support (YubiKey)** | ❌ **v1 EXCLUDED** | Adds complexity; platform-specific | v2 consideration |
| **Secure enclave integration** | ❌ **v1 EXCLUDED** | iOS/Android only; limited benefit | v2 consideration |
| **Biometric unlock** | ❌ **v1 EXCLUDED** | Authentication ≠ encryption; security theater risk | v2 with clear disclaimers |
| **Hidden volumes (VeraCrypt-style)** | ❌ **v1 EXCLUDED** | Massive complexity; duress mode sufficient | Unlikely |
| **Steganography** | ❌ **v1 EXCLUDED** | Limited practical value; complexity | No plans |
| **Ed25519 vault signatures** | ❌ **v1 EXCLUDED** | Audit finding: undefined in file format | v1.1+ after format extension |

**Decision**: These features add complexity without proportional security benefit for v1.0 threat model.

**Rationale**:
1. v1.0 focuses on solid fundamentals over feature breadth
2. Each feature increases audit scope and attack surface
3. "Simple and secure" beats "complex and probably secure"

---

### 4.2 Excluded: Sync & Sharing Features

| Feature | Status | Reason | Future Consideration |
|---------|--------|--------|---------------------|
| **Cloud sync** | ❌ **v1 EXCLUDED** | Violates offline-first principle | Never (by design) |
| **Multi-user vaults** | ❌ **v1 EXCLUDED** | Key sharing complexity; revocation hard | v2+ research |
| **Shared entries** | ❌ **v1 EXCLUDED** | Requires multi-user infrastructure | v2+ with multi-user |
| **Real-time collaboration** | ❌ **v1 EXCLUDED** | Requires network; conflict resolution | Never (by design) |
| **Automatic P2P sync** | ❌ **v1 EXCLUDED** | User must explicitly initiate sync | May reconsider |

**Decision**: VoidPad v1.0 is single-user, local-first. P2P sync is manual and optional.

**Rationale**:
1. Sync features are the #1 source of security vulnerabilities in encrypted apps
2. Offline-first is a core value proposition
3. Users wanting cloud sync should use different software

---

### 4.3 Excluded: Convenience Features

| Feature | Status | Reason | Future Consideration |
|---------|--------|--------|---------------------|
| **Password recovery** | ❌ **v1 EXCLUDED** | Any recovery = key escrow = broken encryption | Never (by design) |
| **Automatic updates** | ❌ **v1 EXCLUDED** | Requires network; attack vector | Never (by design) |
| **Browser extension** | ❌ **v1 EXCLUDED** | Extension permissions too broad | Unlikely |
| **Rich text (DOCX/RTF)** | ❌ **v1 EXCLUDED** | Parser complexity; metadata leakage | Markdown only |
| **Embedded media playback** | ❌ **v1 EXCLUDED** | Codec complexity; use external player | v1.1+ consideration |
| **Import from other apps** | ❌ **v1 EXCLUDED** | Each importer is attack surface | v1.x incremental |
| **Plugin/extension system** | ❌ **v1 EXCLUDED** | Sandbox complexity; security audit scope | v2+ research |

**Decision**: Convenience features that compromise security or add significant attack surface are excluded.

**Rationale**:
1. Security software should minimize attack surface
2. Users can work around missing convenience features
3. Users cannot work around security vulnerabilities

---

### 4.4 Excluded: Platform Features

| Feature | Status | Reason | Future Consideration |
|---------|--------|--------|---------------------|
| **Web: Duress mode** | ❌ **v1 EXCLUDED** | Memory inspection defeats purpose | Never on Web |
| **Web: OCR** | ❌ **v1 EXCLUDED** | Binary size; memory constraints | Never on Web |
| **Web: P2P sync** | ❌ **v1 EXCLUDED** | No raw TCP in browser | Never on Web |
| **Web: Large files (>100MB)** | ❌ **v1 EXCLUDED** | Memory constraints | Never on Web |
| **Web: Streaming decryption** | ❌ **v1 EXCLUDED** | No file system access | Never on Web |
| **Mobile: Global hotkeys** | ❌ **v1 EXCLUDED** | OS doesn't support | Never on Mobile |
| **Mobile: System tray** | ❌ **v1 EXCLUDED** | Not applicable to mobile UX | Never on Mobile |

**Decision**: Platform-specific exclusions are permanent constraints, not future features.

**Rationale**:
1. Browser and mobile OS architectures impose hard limits
2. Working around limits creates fragile, insecure code
3. Honest feature parity matrix is better than broken features

---

### 4.5 Excluded: Anti-Features (Will Never Implement)

| Anti-Feature | Status | Reason |
|--------------|--------|--------|
| **Telemetry/analytics** | 🚫 **NEVER** | Violates privacy principles |
| **Crash reporting (external)** | 🚫 **NEVER** | May leak sensitive context |
| **Usage tracking** | 🚫 **NEVER** | Not compatible with security focus |
| **Advertising** | 🚫 **NEVER** | Advertising SDKs are spyware |
| **Third-party integrations requiring network** | 🚫 **NEVER** | Violates offline-first |
| **Mandatory account creation** | 🚫 **NEVER** | No identity required |
| **Remote kill switch** | 🚫 **NEVER** | User owns their data |
| **Government backdoors** | 🚫 **NEVER** | Cryptographic integrity non-negotiable |

**Decision**: These are anti-patterns explicitly prohibited in VoidPad's design philosophy.

**Rationale**:
1. These features benefit vendors, not users
2. Fundamentally incompatible with trustworthy encryption software
3. Listed explicitly so users know what VoidPad will never do

---

## 5. Decision Authority Matrix

| Change Type | Authority Required | Process |
|-------------|-------------------|---------|
| Frozen interface modification | Security Lead + Principal Engineer + User migration plan | RFC + 30-day review |
| Security assumption change | Security Lead + External audit | RFC + security review |
| Platform tier change | Product Lead + Engineering Lead | RFC + 14-day review |
| Feature exclusion reversal | Product Lead + Security review | RFC + impact assessment |
| Anti-feature addition | **PROHIBITED** | Not possible without fork |

---

## 6. Version Commitment

**VoidPad v1.0 commits to**:
1. All frozen interfaces stable through v1.x releases
2. Vault files created in v1.0 openable in any v1.x release
3. Security assumptions maintained or strengthened (never weakened)
4. Platform tier guarantees honored
5. Excluded features remain excluded (features may be added, not removed)

**Breaking changes require v2.0** with:
1. Migration tooling for existing vaults
2. 6-month deprecation notice
3. Long-term support for v1.x security fixes

---

*Document Hash (for integrity): To be computed at release*

*This document is binding. Changes require formal change control.*
