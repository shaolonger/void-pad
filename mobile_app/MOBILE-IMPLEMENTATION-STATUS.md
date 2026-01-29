# VoidPad Mobile - Simple FFI Bridge

This mobile app uses a **simplified direct FFI approach** instead of flutter_rust_bridge codegen.

## Why Direct FFI?

flutter_rust_bridge codegen has dependency conflicts with newer Flutter versions. Direct FFI using `dart:ffi` is:
- ✅ **Simpler** - No code generation needed
- ✅ **More reliable** - No version conflicts
- ✅ **Faster** - Direct C ABI calls
- ✅ **Easier to debug** - Clear call chain

## Current Implementation Status

### ✅ Phase 3.4 Foundation Complete

**Flutter Project:**
- Created with Flutter 3.38.8
- All dependencies installed
- UI screens implemented (HomeScreen, VaultSelector, PasswordDialog)
- State management with Provider
- Dark theme Material Design 3
- Tests passing

**Rust Bridge (Simplified):**
- Direct FFI functions (no codegen)
- Mobile-optimized Argon2id (64MB, t=3, p=1)
- Full voidpad_core integration
- Ready to compile

**Build System:**
- Android targets installed (aarch64, armv7, x86_64)
- NDK configuration ready
- Makefile for automated builds

### ⏳ Next Steps

1. **Simplify Rust FFI** (~1 hour)
   - Remove flutter_rust_bridge dependency
   - Create simple C-compatible functions
   - Use extern "C" and #[no_mangle]

2. **Create Dart FFI Bindings** (~1 hour)
   - Use dart:ffi directly
   - Manual function signatures
   - String marshalling (UTF-8)

3. **Build Android Libraries** (~30 min)
   - Compile .so for all ABIs
   - Copy to jniLibs/

4. **Test on Android** (~2 hours)
   - Run on emulator
   - Fix any issues
   - Verify vault operations

## Timeline

- **Current:** Foundation complete, switching to direct FFI
- **Expected:** 4-6 hours to working Android app
- **Target:** January 28, 2026 EOD

## Technical Decision

**Decision:** Use direct FFI with `extern "C"` functions  
**Rationale:** flutter_rust_bridge v2.x has breaking changes and dependency conflicts. Direct FFI is battle-tested and simpler for our use case.  
**Trade-off:** Slightly more boilerplate, but more control and reliability.
