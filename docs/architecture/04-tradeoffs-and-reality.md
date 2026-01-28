# VoidPad Trade-offs, Reality Check & Non-Goals

**Version**: 1.0.0  
**Classification**: Design Decision Record  
**Last Updated**: 2026-01-28

---

## 1. Security vs Usability Trade-offs

### 1.1 Comparison Matrix

| Decision | Security Benefit | Usability Cost | Chosen Approach |
|----------|------------------|----------------|-----------------|
| **Argon2id memory** | Higher = more GPU resistant | Longer unlock time; memory pressure | 256MB desktop, 64MB mobile |
| **Auto-lock timeout** | Shorter = less exposure window | More frequent password entry | 5 min (configurable 1-30 min) |
| **Clipboard clear** | Prevents clipboard sniffing | User must re-copy | 30 sec auto-clear |
| **Password requirements** | Stronger entropy | User frustration | 12 char min, entropy meter, no rules |
| **Duress password** | Plausible deniability | Setup complexity | Optional; hidden in advanced settings |
| **Web version** | Accessibility anywhere | Weak security guarantees | Available with prominent warnings |
| **OCR** | Searchable images | Privacy risk; large binary | Opt-in per image; on-device only |
| **P2P sync** | Data ownership | No cloud backup; manual process | Optional feature; explicit pairing |
| **File size limits** | Prevents DoS; memory bounds | Can't store huge files on mobile | 4GB mobile, unlimited desktop |
| **Failed password attempts** | Brute-force protection | Lockout risk | 10 attempts → 1hr lockout (configurable) |

### 1.2 Decision Rationale

#### Why 256MB Argon2id (Desktop)?

**Context**: Argon2id memory parameter directly impacts GPU/ASIC resistance.

**Analysis**:
- 64MB: Crackable with consumer GPUs (~$500 investment)
- 128MB: Requires high-end GPU memory
- 256MB: Exceeds most discrete GPU memory; requires CPU attack
- 512MB+: Excludes low-end machines; poor UX

**Decision**: 256MB balances security (exceeds RTX 4090 12GB) against 3-second unlock time.

**Fallback**: Auto-detect available memory; reduce to 64MB on constrained devices with warning.

#### Why Allow Web Version?

**Arguments Against**:
- Cannot protect keys in memory
- Browser extensions can exfiltrate data
- DevTools inspection trivial
- Gives false sense of security

**Arguments For**:
- Some users only have browser access (work machines, public terminals)
- Lower barrier to adoption → more users benefit from encryption
- Honest disclosure better than no option

**Decision**: Allow web version with:
1. Mandatory security warning at first use
2. Per-session reminder
3. Feature restrictions (no duress mode, no OCR)
4. Prominent recommendation to use desktop app

---

## 2. Features Intentionally NOT Implemented

### 2.1 Cloud Sync / Backup

**Status**: ❌ Not implemented

**Rationale**:
- Eliminates trust in third-party infrastructure
- No attack surface for cloud provider compromise
- No metadata collection by sync services
- True offline-first design

**User Impact**: Manual backup required (file copy, external drive)

**Alternative Offered**: Local P2P sync between user's own devices

### 2.2 Password Recovery / Reset

**Status**: ❌ Not implemented

**Rationale**:
- Any recovery mechanism is an attack vector
- "Forgot password" implies key escrow → defeats encryption
- Social engineering risk

**User Impact**: Lost password = lost data (by design)

**Mitigation**: 
- Clear warning during vault creation
- Password strength meter encourages memorable passphrases
- Optional: user-managed recovery key (encrypted, stored separately)

### 2.3 Multi-User Vaults

**Status**: ❌ Not implemented (v1)

**Rationale**:
- Key sharing complexity
- Access revocation is cryptographically hard
- Increases attack surface significantly

**Future Consideration**: Could implement with per-entry keys + key wrapping per user

### 2.4 Automatic Updates

**Status**: ❌ Not implemented

**Rationale**:
- Requires network connection (violates offline principle)
- Update servers are attack vectors
- Binary replacement risk

**User Impact**: Manual updates from official website/store

**Mitigation**: 
- In-app version check on user request (optional)
- Clear release notes with security implications

### 2.5 Biometric Unlock

**Status**: ❌ Not implemented (v1)

**Rationale**:
- Biometrics are authentication, not encryption
- Key must still exist; biometric just gates access
- Platform-dependent; security varies wildly
- Face ID/fingerprint can be compelled (legal coercion)

**Future Consideration**: Could offer as convenience layer with clear security disclosure

### 2.6 Rich Text Formatting Preservation

**Status**: ⚠️ Limited

**Rationale**:
- Complex formatting (fonts, styles) embeds metadata
- DOCX/RTF parsers are security risks
- Simplicity reduces attack surface

**Implemented**: Markdown support only
- Bold, italic, headers, lists, code blocks
- No embedded fonts or custom styles

### 2.7 Browser Extension

**Status**: ❌ Not implemented

**Rationale**:
- Extensions have broad permissions
- Cross-extension attacks possible
- Audit burden too high

**Alternative**: Dedicated web app (PWA)

---

## 3. Web-Specific Downgrades

### 3.1 Feature Comparison

| Feature | Desktop/Mobile | Web | Reason |
|---------|----------------|-----|--------|
| Duress password | ✅ Full | ❌ Disabled | Memory inspection trivial |
| OCR | ✅ Full | ❌ Disabled | Binary size; memory constraints |
| Video playback | ✅ Streaming | ⚠️ Small files only | No streaming decryption |
| Audio playback | ✅ Streaming | ⚠️ Small files only | Same as video |
| File size limit | 4GB+ | 100MB | IndexedDB limits; memory |
| Argon2id memory | 256MB | 64MB | WASM memory limits |
| Auto-lock | Configurable | Fixed 5 min | Cannot detect tab focus reliably |
| Clipboard protection | ✅ Auto-clear | ❌ None | No clipboard API control |
| Memory protection | ✅ mlock | ❌ None | WASM limitation |
| Vault storage | File system | IndexedDB | Browser storage only |
| Export | Direct save | Download | No FS access |

### 3.2 Disabled with No Alternative

| Feature | Reason |
|---------|--------|
| System tray / background | PWA limitations |
| Global hotkeys | No OS access |
| Print with encryption | Print dialog exposes content |
| Screenshot prevention | Impossible in browser |

---

## 4. Threat Summary

### 4.1 Threats Mitigated

| Threat | Mitigation | Confidence |
|--------|------------|------------|
| Offline brute-force | Argon2id (256MB/4 iter) | High |
| Ciphertext analysis | XChaCha20-Poly1305 semantic security | High |
| Tampering detection | Poly1305 MAC on all blocks | High |
| Chunk reordering | Sequence numbers in AAD | High |
| Key extraction (disk) | Keys never written; derived from password | High |
| Memory extraction (live) | mlock + zeroize | Medium |
| Clipboard sniffing | Auto-clear after 30s | Medium |
| Forensic recovery (file) | Crypto-shredding | Low (SSD limits) |
| Coercion | Duress password | Low (determined adversary) |
| Rogue sync device | Pairing requires physical presence | Medium |

### 4.2 Threats Acknowledged But Not Addressed

| Threat | Reason | Recommended Mitigation |
|--------|--------|------------------------|
| Kernel keylogger | Cannot defend from user-space | Use trusted hardware |
| BIOS/UEFI malware | Below application layer | Secure Boot; hardware attestation |
| Cold boot attack | Memory persists briefly after power-off | Full disk encryption; RAM encryption |
| Screen capture malware | No control over display | Use in secure environment |
| Physical coercion (torture) | Cryptography cannot solve | Legal jurisdiction; duress mode as limited defense |
| Supply chain (compiler) | Reproducible builds help but don't eliminate | Audit builds; diversified compilation |
| Browser memory (Web) | JS GC behavior uncontrollable | Don't use web version for sensitive data |

### 4.3 Threat Acceptance Statement

VoidPad is designed to protect against:
- **Casual adversaries**: Someone who finds your device
- **Opportunistic attackers**: Data breach, lost laptop
- **Targeted offline attacks**: Attacker has vault file, unlimited time
- **Basic malware**: Non-sophisticated user-space programs

VoidPad does **NOT** protect against:
- **Nation-state actors** with hardware implant capabilities
- **Compromised operating systems** at kernel level
- **Physical torture** or legal compulsion
- **Zero-day browser vulnerabilities** (Web version)

---

## 5. Explicit Non-Goals

### 5.1 Out of Scope Threat Actors

| Actor | Rationale |
|-------|-----------|
| Nation-state with hardware access | Requires tamper-resistant hardware (HSM, secure enclave) beyond app scope |
| Compromised CPU (backdoor instructions) | Verification impossible; must trust hardware |
| Malicious compiler/toolchain | Reproducible builds are partial mitigation; full verification impractical |
| Advanced persistent threat (APT) with kernel access | Application-level security cannot defend against kernel compromise |
| Quantum computers | Current threat level low; future version may add post-quantum algorithms |

### 5.2 Out of Scope Functionality

| Feature | Reason |
|---------|--------|
| Steganography | Complexity; limited practical value |
| Hidden volumes (VeraCrypt-style) | Massive implementation complexity; duress mode serves similar purpose |
| Hardware token support (YubiKey) | Adds dependency; desktop-only; v2 consideration |
| Encrypted email integration | Scope creep; use dedicated email client |
| Password manager features | Different threat model; use dedicated password manager |
| Encrypted chat/messaging | Real-time sync requirements violate offline principle |

### 5.3 Platform Non-Support

| Platform | Reason |
|----------|--------|
| Windows 7/8 | EOL; security updates unavailable |
| macOS < 11 | Missing required APIs; EOL |
| Android < 10 | Insufficient crypto APIs; EOL |
| iOS < 14 | Same as Android |
| 32-bit systems | Argon2id memory requirements; declining relevance |

---

## 6. Risk Acceptance Matrix

### 6.1 Known Residual Risks

| Risk ID | Description | Likelihood | Impact | Acceptance |
|---------|-------------|------------|--------|------------|
| R-001 | SSD wear-leveling retains deleted keys | High | High | Accept with disclosure; recommend FDE |
| R-002 | Swap file captures sensitive memory | Medium | High | Mitigate with mlock; warn if fails |
| R-003 | Screen capture captures decrypted content | Medium | Medium | Accept; no technical mitigation |
| R-004 | Browser extension exfiltrates web vault | High | High | Accept; warn users prominently |
| R-005 | Timing side-channel in password check | Low | Medium | Mitigate with constant-time compare |
| R-006 | Crash dump contains sensitive memory | Medium | High | Mitigate with MADV_DONTDUMP; disable core dumps |
| R-007 | IME keylogger captures password | Medium | High | Accept; user responsibility |
| R-008 | Clipboard manager retains copied content | Medium | Medium | Mitigate with auto-clear; warn users |

### 6.2 Security Disclosure Policy

All known limitations documented in:
1. This architecture document
2. In-app security information dialog
3. Website security page
4. README.md security section

No security through obscurity. All design decisions publicly reviewable.

---

## 7. Future Security Considerations

### 7.1 Planned Improvements (v2+)

| Feature | Security Benefit | Complexity |
|---------|------------------|------------|
| Post-quantum key exchange | Future-proof against quantum | High (algorithm selection) |
| Hardware key support | Second factor; phishing resistant | Medium |
| Secure enclave integration (iOS/Android) | Hardware-backed key storage | Medium |
| Memory encryption (where supported) | Cold boot protection | High (platform-specific) |

### 7.2 Monitoring Required

| Development | Implication |
|-------------|-------------|
| WASM memory isolation improvements | May upgrade web security guarantees |
| Post-quantum standardization (NIST) | Select final algorithms |
| New side-channel attacks | Review crypto implementation |
| Platform security API changes | Update memory protection code |

---

## 8. Audit Preparation

### 8.1 Audit Scope Recommendation

**Tier 1 (Critical)**:
- Cryptographic protocol design
- Key derivation and handling
- Memory protection implementation
- Vault file format parser

**Tier 2 (High)**:
- FFI boundary validation
- WASM security model
- Sync protocol
- Random number generation

**Tier 3 (Medium)**:
- UI input validation
- Error handling
- Dependency review

### 8.2 Reproducible Build Requirements

```yaml
# Build reproducibility
rust_version: "1.75.0"  # Pin exact version
target_triple: 
  - x86_64-unknown-linux-gnu
  - x86_64-pc-windows-msvc
  - aarch64-apple-darwin
  - wasm32-unknown-unknown
cargo_lock: committed  # Exact dependency versions
build_flags:
  - "--locked"
  - "--release"
  - "-C target-feature=+aes"  # If AES used
verification:
  - sha256sum of output binaries
  - diffoscope for binary comparison
```

### 8.3 Security Contact

For responsible disclosure:
- Email: security@voidpad.app (example)
- PGP key: Published on website
- Response SLA: 72 hours acknowledgment, 90 days fix timeline
