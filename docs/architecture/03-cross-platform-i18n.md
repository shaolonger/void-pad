# VoidPad Cross-Platform & Internationalization Architecture

**Version**: 1.0.0  
**Classification**: Technical Design Document  
**Last Updated**: 2026-01-28

---

## 1. Core Engine Architecture (Rust)

### 1.1 Module Boundaries

```
┌─────────────────────────────────────────────────────────────────────────┐
│                          VOIDPAD CORE (Rust)                            │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                         PUBLIC API LAYER                         │   │
│  │  ┌──────────────┐ ┌──────────────┐ ┌──────────────────────────┐ │   │
│  │  │  C-FFI API   │ │  WASM API    │ │  Dart FFI (Flutter)      │ │   │
│  │  │  (Desktop)   │ │  (Web)       │ │  (Mobile)                │ │   │
│  │  └──────────────┘ └──────────────┘ └──────────────────────────┘ │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                                    │                                    │
│                                    ▼                                    │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                      FACADE / COORDINATOR                        │   │
│  │  - Session management                                            │   │
│  │  - Operation orchestration                                       │   │
│  │  - Error translation                                             │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                                    │                                    │
│       ┌────────────────────────────┼────────────────────────────┐      │
│       │                            │                            │      │
│       ▼                            ▼                            ▼      │
│  ┌─────────────┐           ┌─────────────┐           ┌─────────────┐  │
│  │   CRYPTO    │           │   STORAGE   │           │   SEARCH    │  │
│  │   MODULE    │           │   MODULE    │           │   MODULE    │  │
│  ├─────────────┤           ├─────────────┤           ├─────────────┤  │
│  │ - KDF       │           │ - Vault I/O │           │ - Tokenizer │  │
│  │ - Encrypt   │           │ - Chunking  │           │ - Index     │  │
│  │ - Decrypt   │           │ - Journal   │           │ - Query     │  │
│  │ - RNG       │           │ - Recovery  │           │ - Blind idx │  │
│  └─────────────┘           └─────────────┘           └─────────────┘  │
│       │                            │                            │      │
│       │                            │                            │      │
│       ▼                            ▼                            ▼      │
│  ┌─────────────┐           ┌─────────────┐           ┌─────────────┐  │
│  │  STREAMING  │           │    OCR      │           │   MEDIA     │  │
│  │   MODULE    │           │   MODULE    │           │   MODULE    │  │
│  ├─────────────┤           ├─────────────┤           ├─────────────┤  │
│  │ - Prefetch  │           │ - Tesseract │           │ - Decode    │  │
│  │ - Buffer    │           │ - Languages │           │ - Thumbnail │  │
│  │ - Seek      │           │ - Metadata  │           │ - Metadata  │  │
│  └─────────────┘           └─────────────┘           └─────────────┘  │
│                                    │                                    │
│                                    ▼                                    │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                      PLATFORM ABSTRACTION                        │   │
│  │  - File system operations                                        │   │
│  │  - Memory protection (mlock/VirtualLock)                         │   │
│  │  - Secure random                                                 │   │
│  │  - Platform-specific security features                           │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

### 1.2 Recommended Crates

| Category | Crate | Version | Justification |
|----------|-------|---------|---------------|
| **Cryptography** | | | |
| Symmetric | `chacha20poly1305` | ^0.10 | Pure Rust, audited, constant-time |
| KDF | `argon2` | ^0.5 | Reference implementation, well-tested |
| Hash | `blake3` | ^1.5 | SIMD-optimized, tree hashing |
| RNG | `getrandom` | ^0.2 | OS CSPRNG abstraction |
| Curve | `x25519-dalek` | ^2.0 | Audited, constant-time |
| Signatures | `ed25519-dalek` | ^2.0 | Audited, batch verification |
| **Memory** | | | |
| Secure wipe | `zeroize` | ^1.7 | Compiler-resistant zeroing |
| Secrets | `secrecy` | ^0.8 | Type-safe secret handling |
| **Storage** | | | |
| Async I/O | `tokio` | ^1.35 | Mature, well-supported |
| UUID | `uuid` | ^1.6 | Standard UUID generation |
| Serialization | `rkyv` | ^0.7 | Zero-copy deserialization |
| **Search** | | | |
| Unicode | `unicode-normalization` | ^0.1 | NFKC normalization |
| Segmentation | `unicode-segmentation` | ^1.10 | Word boundaries |
| CJK | `jieba-rs` | ^0.6 | Chinese word segmentation |
| Japanese | `lindera` | ^0.24 | Japanese tokenization |
| **OCR** | | | |
| Tesseract | `leptess` | ^0.14 | Tesseract wrapper |
| Image | `image` | ^0.24 | Image decoding |
| **FFI** | | | |
| C binding | `cbindgen` | ^0.26 | Generate C headers |
| WASM | `wasm-bindgen` | ^0.2 | JS interop |
| Flutter | `flutter_rust_bridge` | ^2.0 | Dart FFI generation |

### 1.3 Crate Security Policy

1. **Audit Requirements**:
   - Crypto crates: Must have formal audit or extensive peer review
   - Core crates: Reviewed for unsafe blocks
   - Optional crates: Community reputation + minimal unsafe

2. **Dependency Hygiene**:
   - `cargo deny` for license and vulnerability checks
   - `cargo audit` in CI pipeline
   - Pin versions in `Cargo.lock`
   - Maximum 2 levels of transitive dependencies for crypto

3. **WASM Compatibility**:
   - Mark crates with `#[cfg(target_arch = "wasm32")]` when needed
   - Avoid `std::fs`, `std::net` in WASM builds
   - Use `web-sys` for browser APIs

---

## 2. UI Layer Strategy

### 2.1 Platform Matrix

| Platform | UI Framework | Core Integration | Rationale |
|----------|--------------|------------------|-----------|
| **Desktop (Windows/macOS/Linux)** | Tauri 2.x | Rust native | Minimal bundle size; native webview |
| **Mobile (Android/iOS)** | Flutter 3.x | Dart FFI | Mature mobile ecosystem; single codebase |
| **Web** | SvelteKit + WASM | wasm-bindgen | Lightweight; good WASM support |

**Rejected Alternatives**:

| Option | Reason |
|--------|--------|
| Electron | Excessive bundle size (100MB+); memory overhead |
| React Native | Poor desktop support; JS bridge overhead |
| Flutter Desktop | Immature; large binary size; rendering issues |
| Tauri for Mobile | Still experimental as of 2026-01 |
| Qt | C++ complexity; licensing concerns |

### 2.2 Tauri Desktop Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                       TAURI APPLICATION                         │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                    FRONTEND (WebView)                      │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  SvelteKit UI                                        │  │ │
│  │  │  - Components (Svelte)                               │  │ │
│  │  │  - State Management (Svelte stores)                  │  │ │
│  │  │  - i18n (svelte-i18n)                                │  │ │
│  │  │  - Accessibility (ARIA, keyboard nav)                │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  └────────────────────────────┬──────────────────────────────┘ │
│                               │                                 │
│                               │ Tauri Commands (IPC)            │
│                               │ invoke('vault_open', {...})     │
│                               │                                 │
│                               ▼                                 │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                    BACKEND (Rust)                          │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  Tauri Command Handlers                              │  │ │
│  │  │  - Input validation                                  │  │ │
│  │  │  - Rate limiting                                     │  │ │
│  │  │  - Error sanitization                                │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  │                            │                               │ │
│  │                            ▼                               │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  VoidPad Core Library                                │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  └───────────────────────────────────────────────────────────┘ │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 2.3 Flutter Mobile Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                      FLUTTER APPLICATION                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                    DART UI LAYER                           │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  Widgets                                             │  │ │
│  │  │  - Material / Cupertino adaptive                     │  │ │
│  │  │  - Platform-aware components                         │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  State Management (Riverpod)                         │  │ │
│  │  │  - Vault state                                       │  │ │
│  │  │  - Entry list                                        │  │ │
│  │  │  - UI state                                          │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  i18n (flutter_localizations + custom)               │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  └────────────────────────────┬──────────────────────────────┘ │
│                               │                                 │
│                               │ FFI (flutter_rust_bridge)       │
│                               │                                 │
│                               ▼                                 │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                    RUST CORE (dylib)                       │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  libvoidpad_core.so / .dylib                         │  │ │
│  │  │  - Async operations via frb                          │  │ │
│  │  │  - Stream support for large files                    │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  └───────────────────────────────────────────────────────────┘ │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 2.4 IPC/FFI Security

**Attack Surface**:
1. Malformed IPC messages (fuzzing target)
2. Type confusion across boundary
3. Memory corruption via unsafe FFI
4. Race conditions in async operations

**Mitigations**:

```rust
// Tauri command handler example
#[tauri::command]
async fn vault_open(
    path: String,
    password: String,
    state: State<'_, VaultState>,
) -> Result<VaultInfo, VaultError> {
    // 1. Input validation
    let path = sanitize_path(&path)?;
    if password.len() > MAX_PASSWORD_LENGTH {
        return Err(VaultError::InvalidInput("Password too long"));
    }
    
    // 2. Password handling - convert to SecretString immediately
    let password = SecretString::new(password);
    
    // 3. Delegate to core with validated inputs
    let vault = state.core.open_vault(&path, &password).await?;
    
    // 4. Return sanitized response (no internal details)
    Ok(VaultInfo {
        id: vault.id,
        entry_count: vault.entry_count,
        // No paths, keys, or sensitive data
    })
}
```

**FFI Boundary Rules**:
1. All inputs validated before crossing boundary
2. Passwords immediately wrapped in `SecretString`
3. No raw pointers exposed to UI layer
4. Errors translated to safe enum variants
5. Async operations use proper cancellation tokens

---

## 3. Web / WASM Strategy

### 3.1 Security Guarantees Comparison

| Guarantee | Desktop/Mobile | Web/WASM | Gap |
|-----------|----------------|----------|-----|
| Encrypted at rest | ✅ File system | ⚠️ IndexedDB | Browser can clear |
| Key in protected memory | ✅ mlock | ❌ No protection | GC exposure |
| Clipboard isolation | ✅ Controlled | ❌ No control | Extension access |
| Secure deletion | ⚠️ Limited | ❌ Impossible | Browser storage |
| Process isolation | ✅ OS enforced | ⚠️ Same-origin only | Tab isolation varies |
| Anti-debugging | ❌ Limited | ❌ None | DevTools access |

### 3.2 WASM Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                      WEB APPLICATION                            │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                    BROWSER CONTEXT                         │ │
│  │                                                            │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  SvelteKit Frontend (same as Tauri)                  │  │ │
│  │  │  - Shared component library                          │  │ │
│  │  │  - Platform-conditional features                     │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  │                           │                                │ │
│  │                           │                                │ │
│  │                           ▼                                │ │
│  │  ┌─────────────────────────────────────────────────────┐  │ │
│  │  │  WASM Module (voidpad_core_wasm.wasm)                │  │ │
│  │  │  ┌───────────────────────────────────────────────┐  │  │ │
│  │  │  │  Crypto Operations (in WASM linear memory)    │  │  │ │
│  │  │  │  - XChaCha20-Poly1305                         │  │  │ │
│  │  │  │  - Argon2id (reduced params)                  │  │  │ │
│  │  │  │  - BLAKE3                                     │  │  │ │
│  │  │  └───────────────────────────────────────────────┘  │  │ │
│  │  │  ┌───────────────────────────────────────────────┐  │  │ │
│  │  │  │  Storage Adapter                              │  │  │ │
│  │  │  │  - IndexedDB for vault persistence            │  │  │ │
│  │  │  │  - Memory-only mode available                 │  │  │ │
│  │  │  └───────────────────────────────────────────────┘  │  │ │
│  │  └─────────────────────────────────────────────────────┘  │ │
│  │                                                            │ │
│  │  ⚠️ LIMITATIONS:                                           │ │
│  │  - No memory protection                                    │ │
│  │  - Extensions can inject scripts                           │ │
│  │  - DevTools can inspect memory                             │ │
│  │  - Browser may evict IndexedDB                             │ │
│  │                                                            │ │
│  └───────────────────────────────────────────────────────────┘ │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 3.3 Web-Specific Features

**Disabled on Web**:
- Duress password (reduced value; easily inspected)
- OCR (binary too large; use desktop)
- Video streaming (memory constraints)
- Local file system access (no direct FS)

**Web-Only Features**:
- Memory-only mode (no persistence)
- Export to file download
- Import from file upload
- Session timeout (aggressive)

### 3.4 Key Storage Strategy (Web)

```typescript
// Web key management
class WebKeyManager {
  private key: CryptoKey | null = null;
  private lockTimeout: number | null = null;
  
  async unlock(password: string, salt: Uint8Array): Promise<void> {
    // Derive key in WASM (Argon2id)
    const rawKey = await wasmModule.deriveKey(password, salt);
    
    // Import as non-extractable CryptoKey (best effort)
    this.key = await crypto.subtle.importKey(
      'raw',
      rawKey,
      { name: 'AES-GCM' },  // Placeholder; actual crypto in WASM
      false,  // Non-extractable
      ['encrypt', 'decrypt']
    );
    
    // Zero the raw key bytes
    rawKey.fill(0);
    
    // Start auto-lock timer
    this.resetLockTimer();
  }
  
  lock(): void {
    this.key = null;  // GC will eventually collect
    // Note: Cannot guarantee immediate memory wipe
  }
  
  private resetLockTimer(): void {
    if (this.lockTimeout) clearTimeout(this.lockTimeout);
    this.lockTimeout = setTimeout(() => this.lock(), 5 * 60 * 1000);  // 5 min
  }
}
```

### 3.5 User Security Warnings (Mandatory)

**First-time User Warning**:
```
┌─────────────────────────────────────────────────────────────────┐
│                    ⚠️ SECURITY NOTICE                           │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  You are using VoidPad in a web browser.                        │
│                                                                 │
│  The following protections are NOT available:                   │
│                                                                 │
│  ✗ Memory protection for encryption keys                        │
│  ✗ Secure clipboard handling                                    │
│  ✗ Protection from browser extensions                           │
│  ✗ Guaranteed data persistence                                  │
│  ✗ Large file support (video, audio)                            │
│                                                                 │
│  For sensitive data, use the desktop or mobile application.     │
│                                                                 │
│  [Download Desktop App]     [Continue to Web Version]           │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

**Per-Session Warning** (on unlock):
```
┌─────────────────────────────────────────────────────────────────┐
│  ℹ️ Web Session Active                                          │
│                                                                 │
│  • Auto-lock: 5 minutes of inactivity                           │
│  • Do not use browser extensions in this tab                    │
│  • Close this tab when finished                                 │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## 4. Internationalization (i18n)

### 4.1 Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    i18n ARCHITECTURE                            │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                   TRANSLATION FILES                        │ │
│  │  locales/                                                  │ │
│  │  ├── en.json          (English - fallback)                 │ │
│  │  ├── zh-CN.json       (Simplified Chinese)                 │ │
│  │  ├── zh-TW.json       (Traditional Chinese)                │ │
│  │  ├── ja.json          (Japanese)                           │ │
│  │  ├── ko.json          (Korean)                             │ │
│  │  ├── ar.json          (Arabic - RTL)                       │ │
│  │  ├── he.json          (Hebrew - RTL)                       │ │
│  │  ├── de.json          (German)                             │ │
│  │  ├── fr.json          (French)                             │ │
│  │  ├── es.json          (Spanish)                            │ │
│  │  └── ru.json          (Russian)                            │ │
│  └───────────────────────────────────────────────────────────┘ │
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │                   i18n RUNTIME                             │ │
│  │                                                            │ │
│  │  Platform        │  Library                                │ │
│  │  ────────────────┼───────────────────────────────────────  │ │
│  │  Tauri/Web       │  svelte-i18n + ICU MessageFormat        │ │
│  │  Flutter         │  flutter_localizations + intl           │ │
│  │  Rust Core       │  fluent-rs (error messages only)        │ │
│  │                                                            │ │
│  └───────────────────────────────────────────────────────────┘ │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 4.2 Translation File Structure

```json
// en.json
{
  "app": {
    "name": "VoidPad",
    "tagline": "Your secure, offline vault"
  },
  "vault": {
    "create": "Create New Vault",
    "open": "Open Vault",
    "lock": "Lock Vault",
    "password": {
      "enter": "Enter password",
      "confirm": "Confirm password",
      "hint": "Password must be at least 12 characters",
      "strength": {
        "weak": "Weak",
        "fair": "Fair", 
        "strong": "Strong",
        "very_strong": "Very Strong"
      }
    },
    "unlock_progress": "Unlocking vault... {progress}%"
  },
  "entry": {
    "new_note": "New Note",
    "new_file": "Add File",
    "search_placeholder": "Search entries...",
    "empty_state": "No entries yet. Create your first note!",
    "delete_confirm": "Delete \"{name}\"? This cannot be undone."
  },
  "security": {
    "web_warning_title": "Security Limitations",
    "web_warning_body": "The web version cannot provide the same security guarantees as desktop applications.",
    "duress_mode": "Duress Mode",
    "duress_explanation": "A secondary password that reveals decoy content under coercion."
  },
  "errors": {
    "wrong_password": "Incorrect password",
    "vault_corrupted": "Vault file is corrupted",
    "file_too_large": "File exceeds maximum size ({max})"
  },
  "accessibility": {
    "main_navigation": "Main navigation",
    "entry_list": "Entry list",
    "editor_area": "Editor area",
    "search_results": "Search results ({count} items)"
  }
}
```

### 4.3 Dynamic Language Switching

```typescript
// Svelte i18n setup
import { init, register, locale } from 'svelte-i18n';

// Register language loaders (lazy loading)
register('en', () => import('./locales/en.json'));
register('zh-CN', () => import('./locales/zh-CN.json'));
register('ja', () => import('./locales/ja.json'));
register('ar', () => import('./locales/ar.json'));
// ... other languages

init({
  fallbackLocale: 'en',
  initialLocale: getInitialLocale(),
});

function getInitialLocale(): string {
  // 1. Check saved preference
  const saved = localStorage.getItem('voidpad_locale');
  if (saved) return saved;
  
  // 2. Check browser language
  const browserLang = navigator.language;
  if (isSupported(browserLang)) return browserLang;
  
  // 3. Fallback
  return 'en';
}

// Language switch handler
export async function setLanguage(lang: string): Promise<void> {
  await locale.set(lang);
  localStorage.setItem('voidpad_locale', lang);
  document.documentElement.lang = lang;
  document.documentElement.dir = isRTL(lang) ? 'rtl' : 'ltr';
}
```

### 4.4 RTL (Right-to-Left) Support

**RTL Languages**: Arabic (`ar`), Hebrew (`he`), Persian (`fa`), Urdu (`ur`)

**CSS Strategy**:
```css
/* Base styles with logical properties */
.container {
  /* Use logical properties instead of physical */
  padding-inline-start: 1rem;  /* Not padding-left */
  padding-inline-end: 0.5rem;  /* Not padding-right */
  margin-block-start: 1rem;    /* Not margin-top */
}

/* Direction-aware flexbox */
.toolbar {
  display: flex;
  flex-direction: row;
  /* Automatically reverses in RTL */
}

/* Explicit RTL overrides when needed */
[dir="rtl"] .icon-arrow {
  transform: scaleX(-1);  /* Mirror arrows */
}

[dir="rtl"] .sidebar {
  border-inline-end: 1px solid var(--border-color);
}
```

**Component Considerations**:

| Component | RTL Handling |
|-----------|--------------|
| Text editor | ICU BiDi algorithm; cursor follows text direction |
| Navigation | Menu items flow right-to-left |
| Icons | Directional icons mirrored (arrows, etc.) |
| Progress bars | Fill from right |
| Number input | LTR numbers within RTL context |
| Date picker | Calendar layout respects locale |

### 4.5 Text Input & IME

**CJK Input Handling**:
```typescript
// Handle IME composition events
let isComposing = false;

function handleCompositionStart() {
  isComposing = true;
}

function handleCompositionEnd(event: CompositionEvent) {
  isComposing = false;
  // Process the final composed text
  handleInput(event.data);
}

function handleKeyDown(event: KeyboardEvent) {
  if (isComposing) {
    // Don't process keystrokes during IME composition
    return;
  }
  // Normal key handling
}
```

**Search Tokenization by Language**:
```rust
// Rust tokenizer selection
fn tokenize(text: &str, lang: &str) -> Vec<String> {
    match lang {
        "zh" | "zh-CN" | "zh-TW" => {
            // Use jieba for Chinese word segmentation
            jieba_rs::cut(text, true).map(|s| s.to_string()).collect()
        }
        "ja" => {
            // Use lindera for Japanese
            lindera_tokenizer::tokenize(text)
                .map(|t| t.text.to_string())
                .collect()
        }
        "ko" => {
            // Korean: mecab-ko or similar
            korean_tokenizer::tokenize(text)
        }
        _ => {
            // Unicode word boundaries for others
            text.unicode_words().map(|s| s.to_lowercase()).collect()
        }
    }
}
```

---

## 5. Offline-Only P2P Sync (Optional Feature)

### 5.1 Design Principles

1. **No Cloud**: All sync is device-to-device
2. **End-to-End Encrypted**: Sync payload encrypted before transmission
3. **User Initiated**: No automatic sync; explicit action required
4. **LAN Only** (default): Optional internet relay disabled by default

### 5.2 Pairing Protocol

```
┌─────────────────────────────────────────────────────────────────┐
│                    QR-BASED PAIRING PROTOCOL                    │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  DEVICE A (Initiator)              DEVICE B (Responder)         │
│  ─────────────────────             ─────────────────────        │
│                                                                 │
│  1. Generate ephemeral X25519 keypair                           │
│     pk_a, sk_a = X25519_keygen()                                │
│                                                                 │
│  2. Generate pairing code                                       │
│     code = base32(pk_a || random_session_id)                    │
│                                                                 │
│  3. Display QR code ─────────────────────────► 4. Scan QR code  │
│     ┌─────────┐                                   │             │
│     │ ▄▄▄ ▄▄▄ │                                   │             │
│     │ ▄▄▄ ▄▄▄ │                                   ▼             │
│     │ ▄▄▄ ▄▄▄ │                              5. Generate keypair│
│     └─────────┘                                 pk_b, sk_b      │
│                                                                 │
│  8. Derive shared secret ◄───────────────────── 6. Send pk_b   │
│     shared = X25519(sk_a, pk_b)                    (via LAN)    │
│                                                                 │
│  9. Derive sync keys                            7. Derive same  │
│     sync_key = BLAKE3-KDF(shared, "sync")          shared key   │
│                                                                 │
│  10. Exchange encrypted vault                                   │
│      manifests for diff calculation                             │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 5.3 LAN Discovery

```rust
// mDNS/DNS-SD for local discovery
const SERVICE_TYPE: &str = "_voidpad._tcp.local.";

struct LanDiscovery {
    mdns: ServiceDaemon,
    devices: Vec<DiscoveredDevice>,
}

impl LanDiscovery {
    fn advertise(&self, device_name: &str) -> Result<()> {
        let service = ServiceInfo::new(
            SERVICE_TYPE,
            device_name,
            &self.local_hostname(),
            self.local_ip(),
            SYNC_PORT,
            None,
        )?;
        self.mdns.register(service)
    }
    
    fn discover(&mut self) -> impl Stream<Item = DiscoveredDevice> {
        self.mdns.browse(SERVICE_TYPE)
    }
}
```

### 5.4 Sync Protocol

**Delta Sync** (not full vault transfer):

```rust
struct SyncManifest {
    vault_id: Uuid,
    entries: Vec<EntryManifest>,
}

struct EntryManifest {
    entry_id: Uuid,
    version: u64,           // Monotonic version counter
    content_hash: [u8; 32], // BLAKE3 of encrypted content
    deleted: bool,
}

// Calculate diff
fn calculate_sync_delta(local: &SyncManifest, remote: &SyncManifest) -> SyncDelta {
    let mut to_send = Vec::new();
    let mut to_receive = Vec::new();
    let mut conflicts = Vec::new();
    
    for local_entry in &local.entries {
        match remote.entries.iter().find(|e| e.entry_id == local_entry.entry_id) {
            None => to_send.push(local_entry.entry_id),
            Some(remote_entry) => {
                if local_entry.version > remote_entry.version {
                    to_send.push(local_entry.entry_id);
                } else if local_entry.version < remote_entry.version {
                    to_receive.push(local_entry.entry_id);
                } else if local_entry.content_hash != remote_entry.content_hash {
                    // Same version but different content = conflict
                    conflicts.push(local_entry.entry_id);
                }
            }
        }
    }
    
    SyncDelta { to_send, to_receive, conflicts }
}
```

### 5.5 Conflict Resolution

**Strategy**: Last-Writer-Wins with manual override option

```rust
enum ConflictResolution {
    KeepLocal,
    KeepRemote,
    KeepBoth,  // Creates a copy
    Manual,    // User decides
}

struct ConflictInfo {
    entry_id: Uuid,
    local_modified: DateTime<Utc>,
    remote_modified: DateTime<Utc>,
    local_preview: String,   // First 100 chars
    remote_preview: String,
}
```

**User Interface for Conflicts**:
```
┌─────────────────────────────────────────────────────────────────┐
│  ⚠️ Sync Conflict Detected                                      │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  Entry: "Meeting Notes - Jan 2026"                              │
│                                                                 │
│  ┌─────────────────────────┐ ┌─────────────────────────┐       │
│  │  THIS DEVICE            │ │  OTHER DEVICE           │       │
│  │  Modified: 10:30 AM     │ │  Modified: 10:45 AM     │       │
│  │  ─────────────────────  │ │  ─────────────────────  │       │
│  │  "The meeting covered   │ │  "Discussion points:    │       │
│  │   three main topics..." │ │   1. Budget review..."  │       │
│  └─────────────────────────┘ └─────────────────────────┘       │
│                                                                 │
│  [Keep This]  [Keep Other]  [Keep Both]  [View Full Diff]       │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 5.6 Sync Security Considerations

| Concern | Mitigation |
|---------|------------|
| MITM during pairing | Out-of-band verification (QR code) |
| Replay attacks | Nonce per message; session binding |
| Rogue device sync | Device must prove vault password knowledge |
| Metadata leakage | Entry counts visible; consider padding |
| Network sniffing | All payload encrypted with sync_key |

**NOT Protected Against**:
- Malicious paired device (full trust after pairing)
- Traffic analysis (sync timing observable)
- Compromised device (has vault password)
