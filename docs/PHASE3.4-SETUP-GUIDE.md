# Phase 3.4: Mobile Integration (Flutter) - Setup Guide

**Status:** 🟡 Requires Flutter SDK Installation  
**Estimated Time:** 9 days  
**Prerequisites:** Rust toolchain, Android SDK / Xcode

---

## Prerequisites Installation

### 1. Install Flutter SDK (Required)

**Windows:**
```powershell
# Download Flutter SDK from https://flutter.dev/docs/get-started/install/windows
# Extract to C:\src\flutter
# Add to PATH: C:\src\flutter\bin

# Verify installation
flutter doctor
```

**Expected Output:**
```
[✓] Flutter (Channel stable, 3.x.x)
[✓] Android toolchain - develop for Android devices
[✓] Chrome - develop for the web
[!] Android Studio (not required, but recommended)
[✓] VS Code (version x.x.x)
```

### 2. Install Android Development Tools

```powershell
# Install Android SDK via Android Studio or command line tools
# Set ANDROID_HOME environment variable

# Accept licenses
flutter doctor --android-licenses
```

### 3. Install iOS Development Tools (macOS only)

```bash
# Install Xcode from App Store
xcode-select --install

# Install CocoaPods
sudo gem install cocoapods
```

---

## Project Structure Plan

```
mobile-app/
├── android/                 # Android native code
│   ├── app/
│   │   ├── src/main/
│   │   │   ├── jniLibs/    # .so files (arm64-v8a, armeabi-v7a, x86_64)
│   │   │   └── AndroidManifest.xml
│   │   └── build.gradle
│   └── gradle.properties
├── ios/                     # iOS native code
│   ├── Runner/
│   │   ├── Frameworks/     # .dylib files
│   │   └── Info.plist
│   └── Podfile
├── lib/                     # Dart code
│   ├── main.dart           # App entry point
│   ├── bridge/
│   │   ├── generated.dart  # flutter_rust_bridge generated
│   │   └── bridge_wrapper.dart
│   ├── screens/
│   │   ├── home_screen.dart
│   │   ├── vault_screen.dart
│   │   └── settings_screen.dart
│   └── models/
│       ├── session_state.dart
│       └── vault_info.dart
├── rust/                    # Rust FFI wrapper
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs          # flutter_rust_bridge API
│       └── api.rs          # Mobile-specific API
├── pubspec.yaml            # Flutter dependencies
├── Makefile                # Build automation
└── README.md
```

---

## Step-by-Step Implementation

### Task 1: Create Flutter Project

```powershell
# Navigate to repository root
cd C:\works\github\void-pad

# Create Flutter app
flutter create --org com.voidpad --platforms=android,ios mobile-app

# Navigate to project
cd mobile-app
```

### Task 2: Add Dependencies

**pubspec.yaml:**
```yaml
name: voidpad_mobile
description: VoidPad Mobile - Secure offline-first notebook

environment:
  sdk: '>=3.0.0 <4.0.0'

dependencies:
  flutter:
    sdk: flutter
  
  # Rust FFI bridge
  flutter_rust_bridge: ^2.0.0
  ffi: ^2.1.0
  
  # State management
  provider: ^6.1.0
  
  # Storage
  path_provider: ^2.1.0
  
  # UI
  material_design_icons_flutter: ^7.0.0
  
  # File picker
  file_picker: ^6.1.0
  
  # Biometrics
  local_auth: ^2.1.0

dev_dependencies:
  flutter_test:
    sdk: flutter
  flutter_lints: ^3.0.0
  ffigen: ^11.0.0
```

### Task 3: Setup Rust FFI Bridge

**mobile-app/rust/Cargo.toml:**
```toml
[package]
name = "voidpad_mobile_bridge"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["staticlib", "cdylib"]

[dependencies]
voidpad_core = { path = "../../" }
flutter_rust_bridge = "2.0"
anyhow = "1.0"

[build-dependencies]
flutter_rust_bridge_codegen = "2.0"
```

**mobile-app/rust/src/api.rs:**
```rust
use flutter_rust_bridge::frb;
use voidpad_core::{Session, SessionConfig, Platform};

#[frb(sync)]
pub fn initialize_session() -> Session {
    let config = SessionConfig {
        auto_lock_timeout: 300,
        platform: Platform::Mobile,
        argon2_params: Some(Argon2Params {
            memory_cost: 64 * 1024, // 64MB for mobile
            time_cost: 3,
            parallelism: 1,
        }),
    };
    Session::new(config)
}

#[frb(sync)]
pub fn create_vault(path: String, password: String) -> Result<(), String> {
    // Implementation
}

#[frb(sync)]
pub fn open_vault(path: String) -> Result<(), String> {
    // Implementation
}

#[frb(sync)]
pub fn unlock_vault(password: String) -> Result<(), String> {
    // Implementation
}

#[frb(sync)]
pub fn lock_vault() -> Result<(), String> {
    // Implementation
}

#[frb(sync)]
pub fn get_session_state() -> String {
    // Implementation
}
```

### Task 4: Generate FFI Bindings

```powershell
# Install flutter_rust_bridge_codegen
cargo install flutter_rust_bridge_codegen

# Generate bindings
cd mobile-app
flutter_rust_bridge_codegen generate \
  --rust-input rust/src/api.rs \
  --dart-output lib/bridge/generated.dart
```

### Task 5: Build Rust for Mobile Platforms

**Makefile:**
```makefile
.PHONY: android-arm64 android-armv7 android-x86_64 ios-all

# Android builds
android-arm64:
	cargo build --release --target aarch64-linux-android
	cp ../target/aarch64-linux-android/release/libvoidpad_mobile_bridge.so \
	   android/app/src/main/jniLibs/arm64-v8a/

android-armv7:
	cargo build --release --target armv7-linux-androideabi
	cp ../target/armv7-linux-androideabi/release/libvoidpad_mobile_bridge.so \
	   android/app/src/main/jniLibs/armeabi-v7a/

android-x86_64:
	cargo build --release --target x86_64-linux-android
	cp ../target/x86_64-linux-android/release/libvoidpad_mobile_bridge.so \
	   android/app/src/main/jniLibs/x86_64/

# iOS builds
ios-all:
	cargo build --release --target aarch64-apple-ios
	cargo build --release --target x86_64-apple-ios
	lipo -create \
	  ../target/aarch64-apple-ios/release/libvoidpad_mobile_bridge.a \
	  ../target/x86_64-apple-ios/release/libvoidpad_mobile_bridge.a \
	  -output ios/Runner/Frameworks/libvoidpad_mobile_bridge.dylib
```

### Task 6: Install Rust Targets

```powershell
# Android targets
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
rustup target add x86_64-linux-android

# iOS targets (macOS only)
rustup target add aarch64-apple-ios
rustup target add x86_64-apple-ios
```

### Task 7: Configure Android NDK

**~/.cargo/config.toml:**
```toml
[target.aarch64-linux-android]
ar = "C:/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-ar.exe"
linker = "C:/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android30-clang.cmd"

[target.armv7-linux-androideabi]
ar = "C:/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-ar.exe"
linker = "C:/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/windows-x86_64/bin/armv7a-linux-androideabi30-clang.cmd"

[target.x86_64-linux-android]
ar = "C:/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-ar.exe"
linker = "C:/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/windows-x86_64/bin/x86_64-linux-android30-clang.cmd"
```

### Task 8: Basic Flutter UI

**lib/main.dart:**
```dart
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'screens/home_screen.dart';
import 'bridge/bridge_wrapper.dart';

void main() {
  runApp(const VoidPadApp());
}

class VoidPadApp extends StatelessWidget {
  const VoidPadApp({super.key});

  @override
  Widget build(BuildContext context) {
    return ChangeNotifierProvider(
      create: (_) => VaultState(),
      child: MaterialApp(
        title: 'VoidPad',
        theme: ThemeData(
          primarySwatch: Colors.deepPurple,
          brightness: Brightness.dark,
        ),
        home: const HomeScreen(),
      ),
    );
  }
}
```

**lib/screens/home_screen.dart:**
```dart
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../bridge/bridge_wrapper.dart';

class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('🔒 VoidPad'),
      ),
      body: Consumer<VaultState>(
        builder: (context, state, child) {
          if (state.isUnlocked) {
            return _buildUnlockedView(context, state);
          } else if (state.isLocked) {
            return _buildLockedView(context, state);
          } else {
            return _buildNoVaultView(context, state);
          }
        },
      ),
    );
  }

  Widget _buildNoVaultView(BuildContext context, VaultState state) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          const Icon(Icons.lock_outline, size: 100, color: Colors.grey),
          const SizedBox(height: 20),
          const Text('No vault open', style: TextStyle(fontSize: 20)),
          const SizedBox(height: 40),
          ElevatedButton.icon(
            icon: const Icon(Icons.create_new_folder),
            label: const Text('Create New Vault'),
            onPressed: () => _createVault(context, state),
          ),
          const SizedBox(height: 10),
          OutlinedButton.icon(
            icon: const Icon(Icons.folder_open),
            label: const Text('Open Existing Vault'),
            onPressed: () => _openVault(context, state),
          ),
        ],
      ),
    );
  }

  Widget _buildLockedView(BuildContext context, VaultState state) {
    final passwordController = TextEditingController();
    
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            const Icon(Icons.lock, size: 100, color: Colors.orange),
            const SizedBox(height: 20),
            const Text('Vault is locked', style: TextStyle(fontSize: 20)),
            const SizedBox(height: 40),
            TextField(
              controller: passwordController,
              obscureText: true,
              decoration: const InputDecoration(
                labelText: 'Password',
                border: OutlineInputBorder(),
              ),
            ),
            const SizedBox(height: 20),
            ElevatedButton(
              onPressed: () {
                state.unlockVault(passwordController.text);
              },
              child: const Text('Unlock'),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildUnlockedView(BuildContext context, VaultState state) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          const Icon(Icons.lock_open, size: 100, color: Colors.green),
          const SizedBox(height: 20),
          const Text('Vault unlocked', style: TextStyle(fontSize: 20)),
          const SizedBox(height: 40),
          ElevatedButton.icon(
            icon: const Icon(Icons.lock),
            label: const Text('Lock Vault'),
            onPressed: () => state.lockVault(),
          ),
        ],
      ),
    );
  }

  void _createVault(BuildContext context, VaultState state) {
    // Show create vault dialog
  }

  void _openVault(BuildContext context, VaultState state) {
    // Show file picker
  }
}
```

---

## Testing Strategy

### Unit Tests
```dart
import 'package:flutter_test/flutter_test.dart';
import 'package:voidpad_mobile/bridge/bridge_wrapper.dart';

void main() {
  test('Initialize session', () {
    final session = initializeSession();
    expect(session, isNotNull);
  });

  test('Create vault', () {
    final result = createVault('/tmp/test.vpad', 'password123');
    expect(result, isNull); // null means success
  });
}
```

### Integration Tests
```dart
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:voidpad_mobile/main.dart' as app;

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('Full vault lifecycle', (tester) async {
    app.main();
    await tester.pumpAndSettle();

    // Find and tap create button
    await tester.tap(find.text('Create New Vault'));
    await tester.pumpAndSettle();

    // Enter password
    await tester.enterText(find.byType(TextField).first, 'password123');
    await tester.tap(find.text('Create'));
    await tester.pumpAndSettle();

    // Verify unlocked state
    expect(find.text('Vault unlocked'), findsOneWidget);
  });
}
```

---

## Memory Protection Considerations

### Mobile Limitations (Must Document)

**Android:**
- No mlock() equivalent - pages can be swapped
- Mitigation: Use reduced Argon2id parameters (64MB instead of 1GB)
- Rely on full-disk encryption and secure element where available

**iOS:**
- Better: Data Protection API prevents swapping when device is locked
- Use NSDataWritingFileProtectionComplete
- Still reduce Argon2id to 64-128MB for compatibility

**Documentation Required:**
```markdown
## Mobile Security Limitations

⚠️ **Important**: Mobile platforms do not support the same level of memory
protection as desktop platforms.

### Android
- No guaranteed prevention of memory swapping to disk
- Passwords may temporarily exist in swap files
- **Mitigation**: Device must use full-disk encryption (FDE)

### iOS  
- Better protection via Data Protection API
- Memory is protected when device is locked
- **Recommendation**: Always lock device when not in use

### Argon2id Parameters
Mobile uses reduced parameters due to memory constraints:
- Memory: 64MB (vs 1GB desktop)
- Time cost: 3 (vs 4 desktop)
- Parallelism: 1 (vs 4 desktop)

This reduces security margin but maintains usability on mobile hardware.
```

---

## Build Commands

```powershell
# Install dependencies
flutter pub get

# Generate FFI bindings
make generate-bindings

# Build Android APK
make android-all
flutter build apk --release

# Build iOS (macOS only)
make ios-all
flutter build ios --release

# Run on device/emulator
flutter run
```

---

## Next Steps (After Flutter Installation)

1. **Install Flutter SDK** - Follow instructions above
2. **Run `flutter doctor`** - Verify all requirements
3. **Create Flutter project** - `flutter create mobile-app`
4. **Setup Rust bridge** - Add dependencies and generate bindings
5. **Build native libraries** - Compile Rust for Android/iOS
6. **Implement UI** - Create Flutter screens
7. **Test on devices** - Deploy to Android/iOS devices

---

## Current Status

❌ **Blocked**: Flutter SDK not installed  
📋 **Action Required**: Install Flutter and run `flutter doctor`

Once Flutter is installed, we can proceed with:
- Creating the mobile-app directory structure
- Setting up flutter_rust_bridge
- Implementing the mobile UI
- Building native libraries

---

## Estimated Timeline

| Task | Days | Status |
|------|------|--------|
| Install Flutter + setup | 0.5 | ⏳ Pending |
| Create project structure | 1.5 | ⏳ Pending |
| Setup flutter_rust_bridge | 3 | ⏳ Pending |
| Build native libraries | 2 | ⏳ Pending |
| Implement UI | 2 | ⏳ Pending |
| Test on devices | 1 | ⏳ Pending |
| Document limitations | 1 | ⏳ Pending |
| **Total** | **9 days** | |

---

## Resources

- [Flutter Installation](https://flutter.dev/docs/get-started/install)
- [flutter_rust_bridge](https://cjycode.com/flutter_rust_bridge/)
- [Android NDK](https://developer.android.com/ndk)
- [Xcode](https://developer.apple.com/xcode/)
