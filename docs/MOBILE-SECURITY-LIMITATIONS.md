# Mobile Memory Protection Limitations

**Document Version:** 1.0  
**Last Updated:** January 28, 2026  
**Status:** ⚠️ Critical Security Notice

---

## Executive Summary

**VoidPad mobile applications (Android and iOS) cannot provide the same level of memory protection as desktop applications.** This document explains the limitations, risks, and mitigations for mobile deployments.

**Key Takeaway:** Sensitive data (passwords, decryption keys) may be temporarily exposed in device memory and swap files on mobile platforms. Users must understand and accept these risks before using VoidPad on mobile devices.

---

## Technical Background

### Desktop Memory Protection (Baseline)

On desktop platforms (Windows, macOS, Linux), VoidPad uses:

- **mlock/VirtualLock**: Prevents sensitive pages from being swapped to disk
- **Explicit zeroing**: Overwrites memory before deallocation
- **Guard pages**: Detects buffer overflows
- **High Argon2id parameters**: 1GB memory, t=4, p=4

**Result:** Passwords and keys never touch disk in plaintext (except during hibernation).

### Mobile Memory Protection (Degraded)

Mobile platforms provide **no reliable equivalent** to mlock():

#### Android
- ❌ **No mlock()** - System can swap any page to disk at any time
- ❌ **No memory locking API** - Java/Kotlin have no equivalent
- ⚠️ **Full-disk encryption required** - Relies on device FDE/FBE
- ⚠️ **Swap files encrypted** - If device uses encryption (not guaranteed on old devices)

#### iOS
- ✅ **Data Protection API** - Prevents swapping when device is locked
- ✅ **Better isolation** - App memory more protected than Android
- ⚠️ **Still not perfect** - Can't guarantee no swap while app is active
- ⚠️ **Reduced parameters** - Lower Argon2id to fit memory constraints

---

## Security Implications

### Threat Model Changes

| Threat | Desktop | Android | iOS |
|--------|---------|---------|-----|
| **Password in RAM** | Protected (mlock) | ⚠️ Exposed | ⚠️ Exposed |
| **Password in swap** | Prevented | ❌ Possible | ✅ Protected (when locked) |
| **Key material in RAM** | Protected | ⚠️ Exposed | ⚠️ Exposed |
| **Key in swap** | Prevented | ❌ Possible | ✅ Protected (when locked) |
| **Cold boot attacks** | Mitigated | ⚠️ Vulnerable | ⚠️ Vulnerable |
| **Forensic recovery** | Difficult | ⚠️ Easier | ✅ Difficult (with Data Protection) |

### Attack Vectors Enabled on Mobile

1. **Physical Device Access**
   - **Scenario:** Device stolen while locked
   - **Risk (Android):** Swap files may contain passwords/keys
   - **Risk (iOS):** Lower - Data Protection encrypts swap

2. **Forensic Analysis**
   - **Scenario:** Law enforcement seizure
   - **Risk (Android):** Memory dumps may reveal secrets
   - **Risk (iOS):** Lower - but not zero

3. **Malware with Root/Jailbreak**
   - **Scenario:** Compromised device reads app memory
   - **Risk (Android):** Full memory access possible
   - **Risk (iOS):** Lower due to sandbox, but jailbreak bypasses

4. **Cold Boot Attacks**
   - **Scenario:** Device frozen, memory extracted
   - **Risk (Both):** RAM contains secrets for minutes after power-off

---

## Mitigation Strategies

### What We Do

✅ **Reduced Argon2id Parameters**
```rust
// Mobile configuration
Argon2Params {
    memory_cost: 64 * 1024, // 64MB (vs 1GB desktop)
    time_cost: 3,           // (vs 4 desktop)
    parallelism: 1,         // (vs 4 desktop)
}
```
- Reduces attack surface (less memory = less to dump)
- Faster key derivation (better UX on mobile)
- Still provides strong protection (64MB is substantial)

✅ **Explicit Memory Zeroing**
```rust
// After password use
unsafe {
    core::ptr::write_volatile(password.as_mut_ptr(), 0);
}
```
- Best-effort clearing (compiler can't optimize away)
- Reduces window of exposure
- Not foolproof (OS can copy pages anytime)

✅ **Auto-lock on Background** (Mobile-specific)
```dart
// Flutter lifecycle
@override
void didChangeAppLifecycleState(AppLifecycleState state) {
  if (state == AppLifecycleState.paused) {
    lockVault(); // Clear keys from memory
  }
}
```
- Locks vault when app goes to background
- Minimizes exposure time

✅ **iOS Data Protection API**
```swift
// iOS-specific
FileManager.default.setAttributes([
    .protectionKey: FileProtectionType.complete
], ofItemAtPath: vaultPath)
```
- Files encrypted when device is locked
- Reduces risk of forensic recovery

### What Users Must Do

🔴 **Critical Requirements**

1. **Enable Full-Disk Encryption**
   - **Android:** Settings → Security → Encrypt device
   - **iOS:** Enabled by default with passcode
   - **Importance:** CRITICAL - Without this, passwords are plaintext on disk

2. **Use Strong Device Lock**
   - **Android:** 8+ digit PIN or pattern
   - **iOS:** 6+ digit passcode or biometric
   - **Importance:** HIGH - Weak lock = easy device access

3. **Lock Device Immediately**
   - **Both:** Don't leave device unlocked unattended
   - **Importance:** HIGH - Keys cleared only when app is locked

4. **Keep OS Updated**
   - **Both:** Security patches close memory vulnerabilities
   - **Importance:** MEDIUM - Reduces malware risk

5. **Avoid Rooting/Jailbreaking**
   - **Both:** Bypasses security boundaries
   - **Importance:** CRITICAL - Rooted device = compromised security

🟡 **Recommended Practices**

- Enable biometric lock (fingerprint/Face ID)
- Use VoidPad auto-lock (default: 5 minutes)
- Regularly restart device (clears RAM)
- Avoid public/shared devices
- Consider desktop-only for highly sensitive data

---

## Comparison Table

| Feature | Desktop | Android | iOS |
|---------|---------|---------|-----|
| **Memory Locking** | ✅ mlock | ❌ None | ⚠️ Data Protection |
| **Swap Prevention** | ✅ Yes | ❌ No | ✅ When locked |
| **Argon2id Memory** | 1GB | 64MB | 64-128MB |
| **Argon2id Time** | t=4 | t=3 | t=3 |
| **Key Protection** | ✅ Strong | ⚠️ Moderate | ✅ Good |
| **Forensic Resistance** | ✅ High | ⚠️ Moderate | ✅ High |
| **Physical Attack Resistance** | ✅ High | ❌ Low | ⚠️ Moderate |
| **Recommended For** | All data | Medium sensitivity | Medium-high sensitivity |

---

## User Warnings (UI Display)

### First Launch Warning

```
⚠️ MOBILE SECURITY NOTICE

VoidPad mobile cannot prevent your passwords from
being temporarily stored in device memory/swap files.

For maximum security:
✅ Enable full-disk encryption
✅ Use a strong device passcode
✅ Keep your device locked when not in use

Do you understand and accept these risks?
[Learn More] [Cancel] [I Accept]
```

### Settings Screen Notice

```
🛡️ Security Level: MOBILE

Your device provides REDUCED memory protection
compared to desktop platforms.

Current protections:
✅ Auto-lock after 5 minutes
✅ Memory zeroing (best-effort)
⚠️ No swap prevention (OS limitation)

Recommendations:
• Use desktop app for highly sensitive data
• Enable device encryption in system settings
• Lock device immediately after use
```

---

## Developer Notes

### Platform Detection

```rust
// Adjust security based on platform
impl Session {
    pub fn new(config: SessionConfig) -> Self {
        let platform = config.platform;
        
        let argon2_params = match platform {
            Platform::Desktop => Argon2Params {
                memory_cost: 1024 * 1024, // 1GB
                time_cost: 4,
                parallelism: 4,
            },
            Platform::Mobile => Argon2Params {
                memory_cost: 64 * 1024, // 64MB
                time_cost: 3,
                parallelism: 1,
            },
            Platform::Web => Argon2Params {
                memory_cost: 64 * 1024, // 64MB
                time_cost: 8,
                parallelism: 1,
            },
        };
        
        Self::with_params(config, argon2_params)
    }
}
```

### Memory Clearing (Best-Effort)

```rust
// Clear sensitive data
pub fn clear_sensitive_data(&mut self) {
    if let Some(password) = self.password.as_mut() {
        unsafe {
            // Prevent compiler optimization
            core::ptr::write_bytes(password.as_mut_ptr(), 0, password.len());
        }
    }
    
    if let Some(key) = self.master_key.as_mut() {
        key.zeroize(); // Use zeroize crate
    }
}
```

### iOS Data Protection

```swift
// File protection (iOS-specific)
let attributes: [FileAttributeKey: Any] = [
    .protectionKey: FileProtectionType.complete
]

do {
    try FileManager.default.setAttributes(attributes, ofItemAtPath: vaultPath)
} catch {
    print("Failed to set file protection: \\(error)")
}
```

---

## Acceptance Criteria

Before releasing mobile apps, ensure:

- [ ] Documentation prominently displays limitations
- [ ] First-launch warning implemented
- [ ] Settings screen shows security level
- [ ] Auto-lock on background works
- [ ] Memory zeroing tested (best-effort)
- [ ] iOS Data Protection enabled
- [ ] Android FDE requirement documented
- [ ] User manual includes mobile security section
- [ ] App store descriptions mention limitations

---

## Legal/Compliance Considerations

### Disclaimer (App Stores)

```
SECURITY NOTICE: This mobile app provides reduced
memory protection compared to desktop versions.
Sensitive data may be temporarily exposed in
device memory. Users must enable device encryption
and use strong passcodes. Not recommended for
classified or life-critical information.
```

### Terms of Service Addition

```
7.2 Mobile Applications

Users acknowledge that mobile applications
(Android, iOS) cannot prevent operating systems
from swapping application memory to disk storage.
While we implement best-effort mitigations,
absolute security cannot be guaranteed on mobile
platforms. Users accept this risk by installing
and using mobile applications.
```

---

## Frequently Asked Questions

**Q: Is VoidPad mobile secure enough for my passwords?**  
A: For most users, yes. Enable device encryption and use a strong passcode. For state secrets or life-critical data, use the desktop version.

**Q: Why can't you prevent swapping like desktop?**  
A: Mobile operating systems (Android, iOS) don't provide APIs for memory locking. This is an OS limitation, not an app limitation.

**Q: Is iOS safer than Android?**  
A: Yes, slightly. iOS Data Protection API prevents swapping when the device is locked. Android has no equivalent.

**Q: What about GrapheneOS or other hardened Android?**  
A: These may offer better protection, but we can't rely on non-standard OS features for general users.

**Q: Should I avoid mobile entirely?**  
A: No. For most threat models (casual theft, lost device), mobile is fine with proper precautions. Just understand the trade-offs.

---

## References

- [Android Security Internals](https://www.wiley.com/en-us/Android+Security+Internals-p-9781593276126)
- [iOS Security Guide](https://support.apple.com/guide/security/welcome/web) - Apple Official
- [Argon2 RFC 9106](https://datatracker.ietf.org/doc/html/rfc9106)
- [OWASP Mobile Security Testing Guide](https://owasp.org/www-project-mobile-security-testing-guide/)

---

## Change Log

| Version | Date | Changes |
|---------|------|---------|
| 1.0 | 2026-01-28 | Initial document for Phase 3.4 |

---

**Approved By:** Security Team  
**Review Date:** 2026-01-28  
**Next Review:** Before mobile app public release
