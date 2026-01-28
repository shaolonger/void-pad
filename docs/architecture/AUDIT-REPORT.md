# VoidPad Architecture Cross-Consistency Audit Report

**Audit Date**: 2026-01-28  
**Auditor Role**: Security Auditor + Implementation Engineer  
**Documents Reviewed**: 5 architecture documents

---

## Executive Summary

This audit identifies **27 issues** across the architecture documents:
- **8 High Risk** (must fix before implementation)
- **12 Medium Risk** (fix in next iteration)
- **7 Low Risk** (address during implementation)

---

## 1. Conceptual Conflicts

### 1.1 Key Derivation Inconsistency

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| CC-01 | **Sub-key derivation method conflict** | Doc 01 vs Doc 05 | **HIGH** | ✅ Yes |

**Details**:
- **Doc 01 (§1.3)**: States sub-keys derived via `BLAKE3-KDF(MasterKey, context, 32)`
- **Doc 05 (§4.5)**: States `HeaderExtension` contains `metadata_key_wrapped` and `content_key_wrapped`, implying keys are wrapped (encrypted), not derived
- **Doc 05 comment**: "In v1, ContentKey and IndexKey derived via BLAKE3-KDF from MasterKey"

**Conflict**: Are sub-keys **derived** (deterministic from MasterKey) or **wrapped** (random keys encrypted by MasterKey)?

**Impact**: Fundamental cryptographic design ambiguity. Wrapped keys allow independent rotation; derived keys are simpler but couple all key lifecycles.

**Recommendation**: Clarify that:
1. V1 uses **derived** keys (no wrapping)
2. Header extension reserved space is for future key wrapping support
3. Update Doc 05 to remove confusion about wrapped keys in v1

---

### 1.2 Chunk Size Specification Conflicts

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| CC-02 | **Chunk size values inconsistent** | Doc 01 vs Doc 02 vs Doc 05 | **MEDIUM** | ✅ Yes |

**Details**:
- **Doc 01 (§1.4)**: "Files ≥ 4MB: 1MB chunks"
- **Doc 02 (§1.3)**: Text/Small: 64KB, Image/Audio: 1MB, Video: 4MB
- **Doc 05 (§5.3)**: Text: 64KB, Images: 1MB, Audio: 1MB, Video: 4MB

**Conflict**: Doc 01 says all files ≥4MB use 1MB chunks, but Doc 02/05 specify 4MB chunks for video.

**Impact**: Implementation will be inconsistent; video streaming performance affected.

**Recommendation**: Standardize on Doc 02/05 specification:
- Text: 64KB (single chunk up to 16MB)
- Image/Audio/PDF: 1MB chunks
- Video/GenericFile: 4MB chunks

---

### 1.3 Duress Mode Availability Conflict

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| CC-03 | **Duress mode on Web contradicted** | Doc 01 vs Doc 03 vs Doc 04 | **MEDIUM** | ✅ Yes |

**Details**:
- **Doc 01 (§5.1)**: Duress password on Web = "⚠️ Reduced value"
- **Doc 03 (§3.3)**: "Duress password (reduced value; easily inspected)" → **Disabled on Web**
- **Doc 04 (§3.1)**: Duress password on Web = "❌ Disabled"

**Conflict**: Is duress mode available on Web with warnings, or completely disabled?

**Impact**: User expectation mismatch; potential false security assumptions.

**Recommendation**: Standardize as **Disabled on Web** (Doc 03/04 position). Update Doc 01 §5.1 to show "❌ Disabled" not "⚠️ Reduced value".

---

### 1.4 Argon2id Mobile Parameters Conflict

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| CC-04 | **Mobile Argon2id memory inconsistent** | Doc 02 vs Doc 04 | **MEDIUM** | ✅ Yes |

**Details**:
- **Doc 02 (§5.3)**: Mobile (high-end): 128MB, Mobile (low-end): 64MB
- **Doc 04 (§1.1)**: "256MB desktop, **64MB mobile**" (no distinction for high-end)

**Conflict**: Does mobile support 128MB on high-end devices or is it uniformly 64MB?

**Impact**: Security vs UX tradeoff unclear; adaptive selection logic undefined.

**Recommendation**: Keep Doc 02 specification (128MB/64MB adaptive). Update Doc 04 to reflect tiered mobile support.

---

### 1.5 Ed25519 Usage Ambiguity

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| CC-05 | **Ed25519 signature scope undefined** | Doc 01 vs Doc 02 | **HIGH** | ✅ Yes |

**Details**:
- **Doc 01 (§1.1)**: Ed25519 for "Vault integrity verification, key authentication"
- **Doc 01 (§2.2 STRIDE-S)**: "Ed25519 signature on vault header"
- **Doc 02**: No mention of Ed25519 in vault format specification

**Conflict**: The vault format (Doc 02/05) has no field for Ed25519 signature. Where is it stored? What is signed?

**Impact**: Signature scheme referenced but never specified in file format = unimplementable.

**Recommendation**: Either:
1. Add signature field to vault header format (96 bytes for signature + public key reference)
2. Remove Ed25519 from v1 scope (signatures added in v2)

---

## 2. Undefined But Referenced Mechanisms

### 2.1 Failed Password Attempt Counter

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| UR-01 | **Failed attempt counter storage undefined** | Doc 01 | **HIGH** | ✅ Yes |

**Details**:
- **Doc 01 (§4.2)**: "Failed attempt counter stored encrypted (prevents reset via file editing)"
- **Doc 02/05**: Vault format has no field for failed attempt counter

**Missing**:
1. Where in vault file is counter stored?
2. What key encrypts it? (Chicken-and-egg: need password to decrypt counter)
3. How is atomic increment ensured?

**Impact**: Anti-brute-force mechanism is unimplementable as specified.

**Recommendation**: Define counter storage:
- Option A: Store in header extension (encrypted with derived key from salt alone)
- Option B: External file paired with vault
- Option C: Remove counter from v1 (simplest)

---

### 2.2 Catalog Rebuild from Entry Scan

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| UR-02 | **Catalog rebuild mechanism undefined** | Doc 02 | **MEDIUM** | ⚠️ Next iteration |

**Details**:
- **Doc 02 (§2.4)**: "Catalog corruption → Rebuild from entry scan"

**Missing**: How to locate entries without catalog?
- Entries are "variable, sequential" with no fixed offset table
- Entry boundaries not discoverable without catalog
- No magic numbers or length prefixes visible without decryption

**Impact**: Recovery from catalog corruption is impossible as designed.

**Recommendation**: Add entry header magic number (`VPENTRY\x00`) at start of each entry block for sequential scanning.

---

### 2.3 Monotonic Counter for Rollback Protection

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| UR-03 | **Monotonic counter implementation undefined** | Doc 01 | **MEDIUM** | ⚠️ Next iteration |

**Details**:
- **Doc 01 (§2.2 STRIDE-T)**: "Rollback attack → Monotonic counter in vault header"
- **Doc 02/05**: No counter field in vault format

**Missing**:
1. Field location in header
2. When counter increments (every write? every entry add?)
3. Verification procedure

**Impact**: Rollback protection is referenced but unimplementable.

**Recommendation**: Add `modification_counter: u64` to header. Increment on any write. Note: single-file counter has limited rollback protection (attacker can restore entire file including counter).

---

### 2.4 Duress Region Size Calculation

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| UR-04 | **Duress region sizing undefined** | Doc 01, Doc 02 | **HIGH** | ✅ Yes |

**Details**:
- **Doc 01 (§4.1)**: "Vault file size may reveal disproportionate content"
- **Doc 02 (§1.1)**: "DURESS REGION (optional, indistinguishable from padding)"

**Missing**:
1. How is duress region size determined?
2. How to balance primary vs duress content to avoid size leakage?
3. Is duress vault independently growable?

**Impact**: Plausible deniability compromised if sizes are obviously disproportionate.

**Recommendation**: Define:
1. Duress region allocated at vault creation with explicit size
2. Primary + Duress + Padding = constant total (user-selected)
3. Warning if primary content exceeds allocated space

---

### 2.5 P2P Sync Password Verification

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| UR-05 | **Sync password verification protocol undefined** | Doc 03 | **HIGH** | ✅ Yes |

**Details**:
- **Doc 03 (§5.6)**: "Rogue device sync → Device must prove vault password knowledge"

**Missing**: How does device prove password knowledge without transmitting password?

**Impact**: Critical security claim without implementation path.

**Recommendation**: Define zero-knowledge proof or challenge-response:
1. Initiator sends random challenge
2. Responder computes `HMAC(MasterKey, challenge)` 
3. Initiator verifies (both have same MasterKey = same password)

---

### 2.6 Tesseract Memory-Only Mode

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| UR-06 | **Tesseract temp file prevention undefined** | Doc 02 | **LOW** | ⚠️ Next iteration |

**Details**:
- **Doc 02 (§4.4)**: "Temp file creation by Tesseract → Memory-only processing mode"
- Risk noted: "Some builds may use temp files"

**Missing**: 
1. Which Tesseract API ensures memory-only operation?
2. Build configuration requirements
3. Verification procedure

**Impact**: OCR may leak plaintext to disk unknowingly.

**Recommendation**: Document specific Tesseract configuration:
- Use `TessBaseAPI::SetImage()` with memory buffer
- Avoid `TessBaseAPI::SetInputName()`
- Test with filesystem monitoring to verify no temp files

---

## 3. Security Commitment vs Implementation Gap

### 3.1 Web Memory Protection Claims

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| SI-01 | **Web key zeroing claims cannot be guaranteed** | Doc 03 | **MEDIUM** | ⚠️ Clarify |

**Details**:
- **Doc 03 (§3.4)**: `rawKey.fill(0)` shown as zeroing mechanism
- **Doc 03 comment**: "Cannot guarantee immediate memory wipe"

**Gap**: Code shows zeroing but JS engine may:
1. Keep copies during optimization
2. Not immediately garbage collect
3. Copy to different memory regions

**Impact**: Security claim ("Zero the raw key bytes") is misleading in browser context.

**Recommendation**: Change documentation to:
- "Best-effort zeroing (not guaranteed in browser)"
- Add explicit warning that key material persists until GC

---

### 3.2 Constant-Time Claims on WASM

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| SI-02 | **Constant-time operations not guaranteed in WASM** | Doc 01 vs Doc 03 | **MEDIUM** | ⚠️ Clarify |

**Details**:
- **Doc 01 (§6.1)**: "All cryptographic operations MUST be constant-time"
- **Doc 03**: WASM crypto operations listed without caveat

**Gap**: WASM execution timing depends on:
1. JIT compilation variations
2. JS interop overhead
3. Browser-specific optimizations

**Impact**: Timing side-channels may exist in WASM version even with constant-time Rust code.

**Recommendation**: Add explicit caveat to Doc 01/03:
- "Constant-time properties may not hold in WASM due to JIT compilation"
- List this as residual risk for Web platform

---

### 3.3 Clipboard Auto-Clear Claim

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| SI-03 | **Clipboard clear doesn't clear clipboard managers** | Doc 01 | **LOW** | ⚠️ Clarify |

**Details**:
- **Doc 01 (§2.2)**: "Clipboard leakage → Auto-clear after 30s"
- **Doc 01 (§2.2)**: "Clipboard managers may persist"

**Gap**: Auto-clear replaces clipboard content but third-party managers (ClipboardFusion, Ditto, Alfred) maintain history.

**Impact**: Users may assume clipboard is secure after 30s.

**Recommendation**: 
- Document that clipboard managers defeat auto-clear
- Consider: Check for known clipboard manager processes and warn user

---

### 3.4 mlock Failure Handling

| ID | Issue | Documents | Risk | Fix Required |
|----|-------|-----------|------|--------------|
| SI-04 | **mlock failure behavior undefined** | Doc 01, Doc 02 | **HIGH** | ✅ Yes |

**Details**:
- **Doc 01 (§3.1)**: "Requires CAP_IPC_LOCK or sufficient RLIMIT_MEMLOCK"
- **Doc 02 (§3.3)**: Code returns `Err(Error::MemoryLockFailed)`

**Gap**: What happens when mlock fails?
1. Refuse to operate? (secure but poor UX)
2. Continue with warning? (usable but less secure)
3. Silently continue? (dangerous)

**Impact**: Implementation may choose wrong behavior.

**Recommendation**: Define explicit policy:
1. First attempt: Try mlock
2. On failure: Show prominent warning to user
3. Require explicit acknowledgment before continuing
4. Log warning (local only)

---

## 4. Platform Feasibility Matrix

### 4.1 Desktop (Windows/macOS/Linux)

| Feature | Feasibility | Notes |
|---------|-------------|-------|
| XChaCha20-Poly1305 | ✅ **Feasible** | Rust crate works natively |
| Argon2id 256MB | ✅ **Feasible** | May need elevated RLIMIT_MEMLOCK on Linux |
| mlock/VirtualLock | ✅ **Feasible** | Platform APIs available |
| Streaming decryption | ✅ **Feasible** | Async I/O via tokio |
| OCR (Tesseract) | ✅ **Feasible** | leptess crate; needs Tesseract install |
| Duress mode | ✅ **Feasible** | File format supports it |
| P2P Sync | ✅ **Feasible** | mDNS + TCP sockets |
| Ed25519 signatures | ✅ **Feasible** | ed25519-dalek crate |
| Clipboard auto-clear | ✅ **Feasible** | Platform clipboard APIs |
| O_DIRECT/F_NOCACHE | ✅ **Feasible** | OS-specific flags available |

**Desktop Issues**:

| ID | Issue | Risk | Fix Required |
|----|-------|------|--------------|
| PF-01 | Windows VirtualLock has working set limits | **LOW** | Document limitation |
| PF-02 | Linux mlock requires privileges or configuration | **LOW** | Provide setup guide |

---

### 4.2 Mobile (Android/iOS)

| Feature | Feasibility | Notes |
|---------|-------------|-------|
| XChaCha20-Poly1305 | ✅ **Feasible** | Rust cross-compilation works |
| Argon2id 128MB | ⚠️ **Conditional** | High-end devices only; may OOM on low-end |
| Memory protection | ❌ **Not feasible** | No mlock on mobile; best-effort zeroize |
| Streaming decryption | ✅ **Feasible** | Works via FFI |
| OCR (Tesseract) | ⚠️ **Conditional** | Large binary; slow on low-end |
| Duress mode | ✅ **Feasible** | Same as desktop |
| P2P Sync | ✅ **Feasible** | May need special permissions |
| Biometric gating | ⚠️ **Conditional** | Not in v1; could add later |
| Clipboard auto-clear | ⚠️ **Conditional** | Android 10+ restricts background clipboard access |
| 4GB file limit | ✅ **Feasible** | Memory constraint, not technical limit |

**Mobile Issues**:

| ID | Issue | Risk | Fix Required |
|----|-------|------|--------------|
| PF-03 | No mlock equivalent on mobile | **HIGH** | Document clearly; recommend device encryption |
| PF-04 | Android GC creates key copies | **MEDIUM** | Use Rust FFI for all crypto (not Dart) |
| PF-05 | iOS App Transport Security may interfere with P2P | **LOW** | Configure entitlements properly |
| PF-06 | Tesseract adds ~30MB to APK/IPA | **LOW** | Make OCR optional download |
| PF-07 | Android clipboard history (Gboard) persists | **MEDIUM** | Warn users; cannot mitigate |

---

### 4.3 Web/WASM

| Feature | Feasibility | Notes |
|---------|-------------|-------|
| XChaCha20-Poly1305 | ✅ **Feasible** | WASM compilation works |
| Argon2id 64MB | ⚠️ **Conditional** | WASM memory limits; may fail on low-RAM devices |
| Memory protection | ❌ **Impossible** | No mlock; GC retains copies |
| Streaming decryption | ❌ **Impossible** | No file system access for streaming |
| OCR | ❌ **Impossible** | Binary too large; no Tesseract WASM |
| Duress mode | ❌ **Impossible** | Memory inspection trivial; defeats purpose |
| P2P Sync | ❌ **Impossible** | No raw TCP/mDNS in browser |
| Ed25519 signatures | ✅ **Feasible** | WASM works |
| Clipboard control | ❌ **Impossible** | No auto-clear API; can only write |
| Secure deletion | ❌ **Impossible** | IndexedDB controlled by browser |
| Large files (>100MB) | ❌ **Impossible** | Memory constraints; IndexedDB quotas |
| Constant-time crypto | ⚠️ **Conditional** | JIT may break timing guarantees |

**Web Issues**:

| ID | Issue | Risk | Fix Required |
|----|-------|------|--------------|
| PF-08 | Keys persist in JS GC indefinitely | **HIGH** | Prominent warning; short session timeouts |
| PF-09 | Browser extensions full access | **HIGH** | Recommend incognito mode; cannot mitigate |
| PF-10 | IndexedDB eviction without warning | **MEDIUM** | Warn users; recommend export backups |
| PF-11 | No streaming = full file in memory | **HIGH** | Enforce 100MB limit strictly |
| PF-12 | Service worker caching may store decrypted content | **MEDIUM** | Configure SW properly; audit cache behavior |
| PF-13 | DevTools heap snapshot exposes all keys | **HIGH** | Document; cannot mitigate |

---

## 5. Summary: Issues Requiring Immediate Fix

### Must Fix Before Implementation (High Risk)

| ID | Issue | Action |
|----|-------|--------|
| CC-01 | Key derivation vs wrapping ambiguity | Clarify v1 uses derivation; reserve header space for future |
| CC-05 | Ed25519 not in file format | Add signature field OR remove from v1 scope |
| UR-01 | Failed password counter storage | Define storage location or remove from v1 |
| UR-04 | Duress region sizing | Define allocation strategy |
| UR-05 | P2P sync password verification | Define HMAC-based proof protocol |
| SI-04 | mlock failure handling | Define explicit policy with user warning |
| PF-03 | Mobile no memory protection | Document limitation prominently |
| PF-08/13 | Web key exposure | Add mandatory warning; consider removing sensitive features |

### Fix in Next Iteration (Medium Risk)

| ID | Issue | Action |
|----|-------|--------|
| CC-02 | Chunk size inconsistency | Standardize across all docs |
| CC-03 | Duress mode on Web | Standardize as Disabled |
| CC-04 | Mobile Argon2id params | Document tiered approach |
| UR-02 | Catalog rebuild mechanism | Add entry magic numbers |
| UR-03 | Monotonic counter | Add field to header |
| SI-01 | Web zeroing claims | Clarify as best-effort |
| SI-02 | WASM constant-time | Add explicit caveat |
| PF-04 | Android GC key copies | Document; keep crypto in Rust |
| PF-07 | Android clipboard history | Warn users |
| PF-10 | IndexedDB eviction | Warn users; prompt export |
| PF-11 | Web file size limit | Enforce strictly in code |
| PF-12 | Service worker caching | Audit and configure |

### Address During Implementation (Low Risk)

| ID | Issue | Action |
|----|-------|--------|
| UR-06 | Tesseract temp files | Document configuration |
| SI-03 | Clipboard managers | Warn users in docs |
| PF-01 | Windows VirtualLock limits | Document |
| PF-02 | Linux mlock privileges | Provide setup guide |
| PF-05 | iOS ATS for P2P | Configure entitlements |
| PF-06 | Tesseract binary size | Make optional |
| PF-09 | Browser extension access | Recommend incognito |

---

## 6. Recommended Document Updates

### 01-security-architecture.md
1. Clarify Ed25519 scope (add to format or defer)
2. Define mlock failure policy
3. Add WASM constant-time caveat
4. Fix duress mode Web status to "Disabled"

### 02-data-architecture.md
1. Add entry magic number for recovery
2. Add failed attempt counter field (or remove reference)
3. Add monotonic counter field
4. Standardize chunk sizes with Doc 01
5. Define duress region sizing strategy

### 03-cross-platform-i18n.md
1. Define P2P sync password verification protocol
2. Clarify web zeroing as "best-effort"
3. Document mobile memory protection limitations

### 04-tradeoffs-and-reality.md
1. Reconcile Argon2id mobile parameters
2. Add "Ed25519 deferred to v2" if not implementing

### 05-deliverables-summary.md
1. Add Ed25519 signature field to format (if implementing)
2. Add entry magic number
3. Add modification counter
4. Remove wrapped key references for v1

---

*End of Audit Report*
