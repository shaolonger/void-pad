# VoidPad

**Local-First, Multi-Modal Encrypted Vault / Notepad**

[![Security](https://img.shields.io/badge/Security-Paranoid-red.svg)]()
[![Offline](https://img.shields.io/badge/Network-100%25%20Offline-green.svg)]()
[![Platforms](https://img.shields.io/badge/Platforms-Desktop%20%7C%20Mobile%20%7C%20Web-blue.svg)]()
[![Build Status](https://img.shields.io/badge/Build-Passing-brightgreen.svg)]()
[![Phase](https://img.shields.io/badge/Phase-4.1%20Complete-blue.svg)]()

---

## 🚀 Development Status

**Phase 1: Core Cryptographic Engine** - ✅ **COMPLETE**  
**Phase 2: Storage Layer** - ✅ **COMPLETE**  
**Phase 3.1: API/FFI Layer** - ✅ **COMPLETE**  
**Phase 4.1: Streaming Decryption** - ✅ **COMPLETE**

All core cryptographic primitives, storage components, and streaming infrastructure have been implemented and tested:

### Phase 1 (Weeks 1-4) ✅
- ✅ Argon2id key derivation (platform-specific parameters)
- ✅ BLAKE3-KDF for sub-key hierarchy
- ✅ XChaCha20-Poly1305 authenticated encryption
- ✅ Secure memory handling (mlock/VirtualLock)
- ✅ 36/36 tests passing

### Phase 2 (Weeks 5-8) ✅
- ✅ Vault file format with versioning
- ✅ Encrypted chunk management (64KB/1MB/4MB)
- ✅ Catalog and blind search indexing
- ✅ Entry CRUD operations (16 entry types)
- ✅ Write-Ahead Logging for crash safety
- ✅ 27/27 tests passing

### Phase 3.1 (Week 9) ✅
- ✅ Public API surface (Facade layer)
- ✅ Session management (lock/unlock)
- ✅ Input validation and sanitization
- ✅ Thread-safe error handling
- ✅ 10/10 tests passing

### Phase 4.1 (Week 15) ✅
- ✅ Prefetch buffer pool (bounded memory)
- ✅ Seekable decryption for media
- ✅ Zero-disk-landing policy
- ✅ Read/Seek trait implementations
- ✅ 13/13 tests passing

**Total Tests**: 86/86 passing (100%)

See completion docs: [Phase 1](docs/PHASE1-COMPLETION.md) | [Phase 2](docs/PHASE2-COMPLETION.md) | [Phase 3.1](docs/PHASE3.1-COMPLETION.md) | [Phase 4.1](docs/PHASE4.1-COMPLETION.md)

---

## What is VoidPad?

VoidPad is a secure, offline-first vault application for storing sensitive notes, documents, images, audio, and video. All data is encrypted locally using modern cryptographic primitives. There is no cloud sync, no telemetry, and no network dependencies.

### Key Properties

| Property | Guarantee |
|----------|-----------|
| **Encryption** | XChaCha20-Poly1305 (256-bit) |
| **Key Derivation** | Argon2id (256MB memory-hard) |
| **Network** | 100% offline (no telemetry, no pings) |
| **Open Source** | Fully auditable |
| **Cross-Platform** | Windows, macOS, Linux, Android, iOS, Web |

---

## Security Model

### What VoidPad Protects Against

✅ **Offline disk access** - Vault files are strongly encrypted  
✅ **Basic malware** - Keys protected in memory (desktop)  
✅ **Casual adversaries** - Strong password requirements  
✅ **Data breach** - Encryption at rest  
✅ **Coercion** - Optional duress password (decoy vault)  

### What VoidPad Does NOT Protect Against

❌ **Kernel-level compromise** - Cannot defend from within user-space  
❌ **Hardware implants** - Beyond software scope  
❌ **Physical torture** - Cryptography cannot solve  
❌ **Nation-state actors** - Requires hardware security modules  
❌ **Browser inspection** (Web version) - Memory exposed to extensions/DevTools  

### Platform Security Levels

| Platform | Security Level | Notes |
|----------|----------------|-------|
| Desktop (Windows/macOS/Linux) | **HIGH** | Full memory protection, all features |
| Mobile (Android/iOS) | **HIGH** | App sandboxing, some limits |
| Web (Browser) | **LOW** | Memory exposed, features limited |

> ⚠️ **Web Version Warning**: The browser version cannot provide the same security guarantees. Use desktop/mobile for sensitive data.

---

## Features

### Core Features (All Platforms)
- 📝 Encrypted text notes (Markdown)
- 📁 Encrypted file storage
- 🔍 Encrypted full-text search
- 🔐 Strong password requirements with entropy meter
- ⏱️ Auto-lock on inactivity

### Desktop/Mobile Only
- 🎭 Duress password (plausible deniability)
- 📷 OCR for images (offline, on-device)
- 🎵 Streaming audio/video playback
- 📱 P2P sync (LAN, QR pairing)
- 📦 Large file support (>4GB)

### Not Implemented (By Design)
- ❌ Cloud sync
- ❌ Password recovery
- ❌ Automatic updates
- ❌ Telemetry/analytics
- ❌ Multi-user vaults

---

## Architecture

```
┌─────────────────────────────────────────────────┐
│                   VoidPad                       │
├─────────────────────────────────────────────────┤
│  ┌───────────┐  ┌───────────┐  ┌───────────┐   │
│  │  Desktop  │  │  Mobile   │  │    Web    │   │
│  │  (Tauri)  │  │ (Flutter) │  │  (WASM)   │   │
│  └─────┬─────┘  └─────┬─────┘  └─────┬─────┘   │
│        │              │              │          │
│        └──────────────┼──────────────┘          │
│                       │                         │
│              ┌────────▼────────┐                │
│              │  VoidPad Core   │                │
│              │     (Rust)      │                │
│              └────────┬────────┘                │
│                       │                         │
│              ┌────────▼────────┐                │
│              │   .vault file   │                │
│              │   (encrypted)   │                │
│              └─────────────────┘                │
└─────────────────────────────────────────────────┘
```

See [Architecture Documentation](./docs/architecture/) for detailed design.

---

## Cryptographic Design

### Key Hierarchy

```
User Password
     │
     └─► Argon2id (m=256MB, t=4, p=4)
              │
              └─► Master Key (256-bit)
                       │
                       ├─► Metadata Key
                       ├─► Content Key ─► Entry Keys
                       └─► Index Key
```

### Algorithms

| Purpose | Algorithm | Rationale |
|---------|-----------|-----------|
| Encryption | XChaCha20-Poly1305 | Nonce-misuse resistant, no AES-NI needed |
| KDF | Argon2id | Memory-hard, GPU/ASIC resistant |
| Hashing | BLAKE3 | Fast, secure, tree-hashing |
| Key Exchange | X25519 | For P2P sync |
| Signatures | Ed25519 | Vault integrity |

---

## Installation

### Desktop

```bash
# From releases (recommended)
# Download from https://github.com/voidpad/voidpad/releases

# From source
git clone https://github.com/voidpad/voidpad.git
cd voidpad
cargo build --release
```

### Mobile

- **Android**: APK from releases or F-Droid (planned)
- **iOS**: TestFlight (planned)

### Web

Visit https://app.voidpad.example (self-hostable, no backend required)

---

## Usage

### Creating a Vault

1. Launch VoidPad
2. Click "Create New Vault"
3. Choose vault location
4. Enter a strong password (12+ characters recommended)
5. Optionally enable duress mode
6. Vault created!

### Security Recommendations

1. **Use a strong passphrase**: 4+ random words or 16+ characters
2. **Enable full-disk encryption**: VoidPad + FDE = defense in depth
3. **Don't use the web version for highly sensitive data**
4. **Configure swap/hibernation**: Disable or encrypt
5. **Close the app when not in use**: Minimizes memory exposure

---

## Documentation

| Document | Description |
|----------|-------------|
| [Security Architecture](./docs/architecture/01-security-architecture.md) | Cryptographic design, threat model |
| [Data Architecture](./docs/architecture/02-data-architecture.md) | Vault format, storage, streaming |
| [Cross-Platform](./docs/architecture/03-cross-platform-i18n.md) | UI, i18n, WASM strategy |
| [Trade-offs](./docs/architecture/04-tradeoffs-and-reality.md) | Design decisions, limitations |
| [Deliverables](./docs/architecture/05-deliverables-summary.md) | Diagrams, specs, checklists |

---

## Building from Source

### Prerequisites

- Rust 1.75+
- Node.js 20+ (for Tauri frontend)
- Flutter 3.x (for mobile)
- Platform-specific: Xcode (macOS/iOS), Android Studio (Android)

### Build Commands

```bash
# Core library
cargo build --release -p voidpad-core

# Desktop (Tauri)
cd apps/desktop
npm install
npm run tauri build

# Mobile (Flutter)
cd apps/mobile
flutter build apk --release  # Android
flutter build ios --release  # iOS

# WASM
cd apps/web
wasm-pack build ../core --target web
npm run build
```

---

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines.

### Security Reports

For security vulnerabilities, please email security@voidpad.example with:
- Description of the issue
- Steps to reproduce
- Potential impact

We aim to acknowledge within 72 hours and resolve within 90 days.

---

## License

[MIT License](./LICENSE)

---

## Acknowledgments

Built with:
- [Rust](https://www.rust-lang.org/)
- [Tauri](https://tauri.app/)
- [Flutter](https://flutter.dev/)
- [SvelteKit](https://kit.svelte.dev/)
- [RustCrypto](https://github.com/RustCrypto)

Cryptographic libraries audited by the community. No custom cryptography.

---

*VoidPad: Your data. Your device. Your control.*
