# VoidPad Security Architecture & Threat Model

**Version**: 1.0.0  
**Classification**: Security-Critical Design Document  
**Last Updated**: 2026-01-28

---

## 1. Cryptographic Design

### 1.1 Primitive Selection

| Purpose | Algorithm | Parameters | Justification |
|---------|-----------|------------|---------------|
| Symmetric Encryption | XChaCha20-Poly1305 | 256-bit key, 192-bit nonce | Nonce-misuse resistant, constant-time, no AES-NI dependency |
| Key Derivation | Argon2id | m=256MB, t=4, p=4 | Memory-hard, GPU/ASIC resistant, hybrid side-channel protection |
| Hashing | BLAKE3 | 256-bit output | Faster than SHA-3, tree-hashing for large files |
| Key Agreement | X25519 | Curve25519 | For optional P2P sync; well-audited, constant-time |
| Digital Signatures | Ed25519 | — | Vault integrity verification, key authentication |

**Rejected Alternatives:**

| Algorithm | Reason for Rejection |
|-----------|---------------------|
| AES-256-GCM | Requires AES-NI for constant-time; 96-bit nonce collision risk at scale |
| ChaCha20-Poly1305 | 64-bit nonce insufficient for per-chunk encryption |
| scrypt | Less tunable than Argon2id; no side-channel variant |
| bcrypt | Not memory-hard; unsuitable for modern GPU attacks |
| PBKDF2 | Trivially parallelizable on GPU; obsolete for high-value targets |

### 1.2 Key Hierarchy

```
                    ┌─────────────────────────────────┐
                    │     User Password / Passphrase  │
                    └─────────────┬───────────────────┘
                                  │
                                  ▼
                    ┌─────────────────────────────────┐
                    │  Argon2id KDF (salt from vault) │
                    │  m=256MB, t=4, p=4              │
                    └─────────────┬───────────────────┘
                                  │
                                  ▼
                    ┌─────────────────────────────────┐
                    │    Master Key (256-bit)         │
                    │    Never stored; derived only   │
                    └─────────────┬───────────────────┘
                                  │
            ┌─────────────────────┼─────────────────────┐
            │                     │                     │
            ▼                     ▼                     ▼
    ┌───────────────┐   ┌─────────────────┐   ┌─────────────────┐
    │ Metadata Key  │   │  Content Key    │   │  Index Key      │
    │ (wrapped)     │   │  (wrapped)      │   │  (wrapped)      │
    └───────┬───────┘   └────────┬────────┘   └────────┬────────┘
            │                    │                     │
            ▼                    ▼                     ▼
    ┌───────────────┐   ┌─────────────────┐   ┌─────────────────┐
    │ Entry headers │   │ Per-Entry Keys  │   │ Search index    │
    │ Folder names  │   │ (random, wrap)  │   │ FTS tokens      │
    └───────────────┘   └────────┬────────┘   └─────────────────┘
                                 │
                    ┌────────────┼────────────┐
                    │            │            │
                    ▼            ▼            ▼
              ┌──────────┐ ┌──────────┐ ┌──────────┐
              │ Entry 1  │ │ Entry 2  │ │ Entry N  │
              │ (chunks) │ │ (chunks) │ │ (chunks) │
              └──────────┘ └──────────┘ └──────────┘
```

### 1.3 Key Derivation Specification

```
Salt             := Random(256 bits), stored in vault header
MasterKey        := Argon2id(password, salt, m=256MB, t=4, p=4, len=32)
MetadataKey      := BLAKE3-KDF(MasterKey, "voidpad.metadata.v1", 32)
ContentKey       := BLAKE3-KDF(MasterKey, "voidpad.content.v1", 32)
IndexKey         := BLAKE3-KDF(MasterKey, "voidpad.index.v1", 32)
```

### 1.4 Per-Entry Encryption

Each entry (note, file) receives:
1. **Entry Key**: `Random(256 bits)` - generated at creation
2. **Wrapped Entry Key**: `XChaCha20-Poly1305(ContentKey, nonce, EntryKey)`
3. **Entry Data**: `XChaCha20-Poly1305(EntryKey, chunk_nonce, chunk_data)`

**Chunk Strategy:**
- Text notes: Single chunk (no streaming needed)
- Files < 4MB: Single chunk
- Files ≥ 4MB: 1MB chunks with independent nonces

### 1.5 Key Rotation

| Scenario | Action |
|----------|--------|
| Password Change | Re-derive MasterKey; re-wrap all sub-keys; Entry Keys unchanged |
| Periodic Rotation | Optional: re-encrypt all Entry Keys with new ContentKey |
| Compromised Entry | Generate new Entry Key; re-encrypt entry data |

### 1.6 Crypto-Shredding

**Definition**: Destruction of encryption keys renders data permanently unrecoverable.

**Implementation**:
1. Overwrite wrapped keys with `Random(key_size)` × 3 passes
2. Call `fsync()` / `FlushFileBuffers()`
3. On SSD: Issue TRIM command (best-effort; see §1.4 residual risks)
4. Wipe Argon2id salt from vault header

**Limitation**: SSD wear-leveling may retain key material in unmapped sectors. Full disk encryption (FDE) is the only reliable mitigation.

---

## 2. Threat Model (STRIDE Analysis)

### 2.1 Attacker Capabilities Matrix

| Attacker Class | Capabilities | In Scope |
|----------------|--------------|----------|
| **A1**: Offline disk access | Full `.vault` file access, unlimited compute | ✅ Yes |
| **A2**: User-space malware | Memory reading, keylogging, clipboard access | ✅ Yes |
| **A3**: Cold boot attack | RAM extraction within 5 minutes of shutdown | ✅ Partial |
| **A4**: Physical coercion | Forced password disclosure | ✅ Duress mode |
| **A5**: Browser adversary | Malicious extension, XSS, DevTools access | ✅ Yes |
| **A6**: Network MITM | (Not applicable - offline only) | N/A |
| **A7**: Kernel/firmware | Compromised OS kernel, BIOS/UEFI | ❌ Out of scope |
| **A8**: Supply chain | Malicious compiler, dependencies | ❌ Out of scope |
| **A9**: Side-channel | Timing, power analysis, EM emanation | ❌ Partial |

### 2.2 STRIDE Threat Analysis

#### S - Spoofing

| Threat | Mitigation | Residual Risk |
|--------|------------|---------------|
| Fake vault file | Ed25519 signature on vault header | Attacker with MasterKey can forge |
| Password phishing | No network; no update mechanism | Out-of-band social engineering |

#### T - Tampering

| Threat | Mitigation | Residual Risk |
|--------|------------|---------------|
| Vault modification | Poly1305 MAC on every encrypted block | None (cryptographic guarantee) |
| Chunk reordering | Chunk sequence numbers in AAD | None |
| Rollback attack | Monotonic counter in vault header | Counter stored in same file; limited protection |

#### R - Repudiation

| Threat | Mitigation | Residual Risk |
|--------|------------|---------------|
| Deny vault ownership | Not addressed (privacy feature) | Intentional non-goal |

#### I - Information Disclosure

| Threat | Mitigation | Residual Risk | Platform |
|--------|------------|---------------|----------|
| Disk forensics | XChaCha20-Poly1305 encryption | SSD wear-leveling | All |
| Memory extraction | mlock/VirtualLock, zeroing | OS may ignore mlock | Desktop |
| Swap/hibernation | Disable swap recommendation; no hibernation file access | User must configure | Desktop |
| Clipboard leakage | Auto-clear after 30s; exclude from history | Clipboard managers may persist | Desktop |
| Browser memory | WASM linear memory isolation | JS GC may retain copies | Web |
| Core dumps | Disable core dumps; RLIMIT_CORE=0 | Requires user action | Linux |
| DevTools inspection | Warn users; consider memory wiping on blur | Cannot prevent determined attacker | Web |

#### D - Denial of Service

| Threat | Mitigation | Residual Risk |
|--------|------------|---------------|
| Vault corruption | Journaled writes; backup prompts | Underlying FS corruption |
| Argon2 resource exhaustion | Progress indicator; cancellation | Poor UX on low-memory devices |

#### E - Elevation of Privilege

| Threat | Mitigation | Residual Risk |
|--------|------------|---------------|
| IPC injection | Strict message validation; no shell execution | FFI bugs possible |
| WASM escape | Sandboxed execution | Browser vulnerabilities |

---

## 3. Memory & Runtime Security

### 3.1 Protected Memory by Platform

| Platform | Mechanism | Effectiveness | Limitations |
|----------|-----------|---------------|-------------|
| **Linux** | `mlock()`, `madvise(MADV_DONTDUMP)` | High | Requires `CAP_IPC_LOCK` or sufficient `RLIMIT_MEMLOCK` |
| **Windows** | `VirtualLock()`, `SecureZeroMemory()` | Medium | Working set limits; no dump exclusion API |
| **macOS** | `mlock()`, `memset_s()` | High | Similar to Linux |
| **iOS** | Data Protection API, Secure Enclave (limited) | Medium | No direct mlock; rely on system |
| **Android** | No mlock for apps; `Arrays.fill()` for zeroing | Low | GC may create copies; root can dump |
| **Web/WASM** | `TypedArray` manual zeroing | Very Low | GC copies; no memory protection |

### 3.2 Memory Handling Requirements

```rust
// Rust implementation pattern
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(ZeroizeOnDrop)]
struct SensitiveKey {
    #[zeroize]
    bytes: [u8; 32],
}

// Platform-specific locking
#[cfg(unix)]
fn lock_memory(ptr: *const u8, len: usize) -> Result<(), Error> {
    unsafe {
        if libc::mlock(ptr as *const libc::c_void, len) != 0 {
            return Err(Error::MemoryLockFailed);
        }
        #[cfg(target_os = "linux")]
        libc::madvise(ptr as *mut libc::c_void, len, libc::MADV_DONTDUMP);
    }
    Ok(())
}

#[cfg(windows)]
fn lock_memory(ptr: *const u8, len: usize) -> Result<(), Error> {
    unsafe {
        if VirtualLock(ptr as *mut c_void, len) == 0 {
            return Err(Error::MemoryLockFailed);
        }
    }
    Ok(())
}
```

### 3.3 What CANNOT Be Prevented

| Risk | Platform | Explanation |
|------|----------|-------------|
| Kernel memory access | All | A compromised kernel can read any process memory |
| DMA attacks | Desktop | Firewire/Thunderbolt DMA; mitigated by IOMMU |
| Spectre/Meltdown | All | CPU speculation; partially mitigated by OS patches |
| WASM GC copies | Web | No control over JS engine memory management |
| Screenshot/screen recording | All | OS-level capture cannot be prevented |
| Input method keylogging | All | IME may log keystrokes before application receives them |

---

## 4. Anti-Forensics & Coercion Resistance

### 4.1 Duress Password (Plausible Deniability)

**Design**: A secondary password that decrypts a decoy vault.

```
┌─────────────────────────────────────────────────────────┐
│                    .vault file                          │
├─────────────────────────────────────────────────────────┤
│  Header (unencrypted)                                   │
│  ├── Magic: "VOIDPAD\x00"                               │
│  ├── Version: 1                                         │
│  ├── Salt_Primary: 32 bytes                             │
│  └── Salt_Duress: 32 bytes (indistinguishable from random) │
├─────────────────────────────────────────────────────────┤
│  Encrypted Region A (Primary - real data)               │
├─────────────────────────────────────────────────────────┤
│  Encrypted Region B (Duress - decoy data)               │
├─────────────────────────────────────────────────────────┤
│  Padding (random, size varies)                          │
└─────────────────────────────────────────────────────────┘
```

**Mechanism**:
1. Both passwords derive keys using their respective salts
2. Try Primary key → if decryption succeeds, show real vault
3. Try Duress key → if decryption succeeds, show decoy vault
4. External observer cannot distinguish which password was used

**Limitations**:
- Vault file size may reveal disproportionate content
- Usage patterns (access times, file modification) leak metadata
- Coercion-resistant only if attacker unaware of feature
- NOT resistant to rubber-hose cryptanalysis (physical torture)

### 4.2 Self-Destruct Triggers

| Trigger | Action | Reversibility |
|---------|--------|---------------|
| N failed password attempts | Crypto-shred MasterKey material | Irreversible |
| Panic gesture (mobile) | Immediate lock + optional shred | Configurable |
| Inactivity timeout | Lock vault; keys zeroed from memory | Re-enter password |
| Duress password + flag | Crypto-shred primary vault silently | Irreversible |

**Implementation Constraints**:
- Failed attempt counter stored encrypted (prevents reset via file editing)
- Counter increment is atomic (no race conditions)
- Shredding completes before any error message displayed

### 4.3 SSD Wear-Leveling Reality

**Problem**: SSDs remap sectors transparently. "Deleted" data may persist in:
- Over-provisioned areas
- Remapped bad blocks
- Wear-leveling reserve

**Mitigations** (all partial):

| Method | Effectiveness | Notes |
|--------|---------------|-------|
| TRIM command | Medium | Only marks blocks for erasure; not immediate |
| Full-drive encryption | High | Encrypted at rest; key destruction = data destruction |
| ATA Secure Erase | High | If supported; takes minutes to hours |
| Physical destruction | Complete | Only reliable method |

**Recommendation**: Users requiring forensic resistance MUST use full-disk encryption (BitLocker, LUKS, FileVault) as a defense-in-depth layer.

### 4.4 Forensic Limitations Disclosure

VoidPad **cannot guarantee** protection against:
- Professional forensic tools with SSD chip-off analysis
- Memory forensics if device seized while running
- Metadata leakage (file access times, vault file existence)
- Traffic analysis if P2P sync used

These limitations MUST be disclosed in-app during vault creation.

---

## 5. Platform-Specific Security Guarantees

### 5.1 Security Guarantee Matrix

| Guarantee | Desktop | Mobile | Web/WASM |
|-----------|---------|--------|----------|
| Encrypted at rest | ✅ Full | ✅ Full | ⚠️ IndexedDB (clearable) |
| Memory protection | ✅ mlock | ⚠️ Limited | ❌ None |
| Key never on disk | ✅ Yes | ✅ Yes | ⚠️ Session only |
| Clipboard protection | ✅ Auto-clear | ✅ Auto-clear | ❌ No control |
| Duress password | ✅ Yes | ✅ Yes | ⚠️ Reduced value |
| Offline guarantee | ✅ 100% | ✅ 100% | ✅ 100% (PWA) |
| Audit logging | ✅ Local | ✅ Local | ⚠️ Console visible |
| Secure deletion | ⚠️ SSD limits | ⚠️ SSD limits | ❌ Browser controls storage |

### 5.2 Web/WASM Security Warnings (MUST Display)

```
┌─────────────────────────────────────────────────────────────┐
│  ⚠️  SECURITY LIMITATIONS - WEB VERSION                     │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  The web version CANNOT provide the same security           │
│  guarantees as the desktop/mobile applications:             │
│                                                             │
│  ❌ Browser extensions can read page memory                 │
│  ❌ DevTools can inspect WASM memory                        │
│  ❌ Keys may persist in JavaScript garbage collector        │
│  ❌ Browser may cache decrypted data unexpectedly           │
│  ❌ No protection against screenshots                       │
│  ❌ Clipboard history cannot be cleared                     │
│                                                             │
│  RECOMMENDATION: Use desktop/mobile app for sensitive data  │
│                                                             │
│  [I Understand the Risks]    [Download Desktop App]         │
└─────────────────────────────────────────────────────────────┘
```

---

## 6. Cryptographic Implementation Requirements

### 6.1 Constant-Time Operations

All cryptographic operations MUST be constant-time:
- Use `subtle` crate for comparisons
- Avoid branching on secret data
- Avoid secret-dependent array indexing

### 6.2 Random Number Generation

| Platform | Source | Fallback |
|----------|--------|----------|
| Desktop/Mobile | `getrandom` crate → OS CSPRNG | None; fail if unavailable |
| Web | `crypto.getRandomValues()` | None; fail if unavailable |

**Entropy Requirements**:
- Key generation: 256 bits minimum
- Nonce generation: 192 bits (XChaCha20)
- Salt generation: 256 bits

### 6.3 Nonce Management

**Strategy**: Random nonces (not counters) for XChaCha20-Poly1305

**Justification**: 
- 192-bit nonce space: collision probability negligible (< 2^-64 after 2^64 encryptions)
- Stateless: no counter persistence needed
- Safe across multiple devices (no coordination)

**Implementation**:
```rust
fn generate_nonce() -> [u8; 24] {
    let mut nonce = [0u8; 24];
    getrandom::getrandom(&mut nonce).expect("CSPRNG failure");
    nonce
}
```

---

## 7. Security Audit Checklist

### 7.1 Pre-Release Audit Requirements

- [ ] Independent cryptographic review of primitives and protocol
- [ ] Memory safety audit (Rust `unsafe` blocks)
- [ ] Fuzzing: vault parser, chunk decryption, metadata parsing
- [ ] Side-channel analysis: timing of password verification
- [ ] Dependency audit: all crates reviewed for CVEs
- [ ] WASM security review: memory isolation verification

### 7.2 Ongoing Security Practices

- [ ] Automated dependency updates with security scanning
- [ ] Reproducible builds for verification
- [ ] Security.txt and vulnerability disclosure policy
- [ ] No telemetry, analytics, or crash reporting that sends data externally
