# VoidPad Mobile Build System
# Builds Rust library for Android platforms

RUST_DIR := rust
ANDROID_DIR := android/app/src/main/jniLibs

# Android ABIs
ANDROID_TARGETS := \
	aarch64-linux-android \
	armv7-linux-androideabi \
	x86_64-linux-android

# Output library name
LIB_NAME := libvoidpad_mobile_bridge.so

.PHONY: all clean android install-targets codegen

all: android

# Install Rust targets for Android
install-targets:
	@echo "Installing Rust targets for Android..."
	rustup target add aarch64-linux-android
	rustup target add armv7-linux-androideabi
	rustup target add x86_64-linux-android
	@echo "Targets installed successfully"

# Generate Flutter Rust Bridge bindings
codegen:
	@echo "Generating Flutter Rust Bridge bindings..."
	cd $(RUST_DIR) && flutter_rust_bridge_codegen generate \
		--rust-input src/api.rs \
		--dart-output ../lib/bridge/native.dart \
		--c-output ../android/app/src/main/cpp/bridge.h
	@echo "Bindings generated successfully"

# Build for all Android targets
android: android-arm64 android-armv7 android-x86_64

# Build for Android ARM64 (most modern devices)
android-arm64:
	@echo "Building for Android ARM64 (aarch64)..."
	@mkdir -p $(ANDROID_DIR)/arm64-v8a
	cd $(RUST_DIR) && cargo build --release --target aarch64-linux-android
	cp $(RUST_DIR)/target/aarch64-linux-android/release/$(LIB_NAME) $(ANDROID_DIR)/arm64-v8a/

# Build for Android ARMv7 (older 32-bit devices)
android-armv7:
	@echo "Building for Android ARMv7..."
	@mkdir -p $(ANDROID_DIR)/armeabi-v7a
	cd $(RUST_DIR) && cargo build --release --target armv7-linux-androideabi
	cp $(RUST_DIR)/target/armv7-linux-androideabi/release/$(LIB_NAME) $(ANDROID_DIR)/armeabi-v7a/

# Build for Android x86_64 (emulators)
android-x86_64:
	@echo "Building for Android x86_64 (emulators)..."
	@mkdir -p $(ANDROID_DIR)/x86_64
	cd $(RUST_DIR) && cargo build --release --target x86_64-linux-android
	cp $(RUST_DIR)/target/x86_64-linux-android/release/$(LIB_NAME) $(ANDROID_DIR)/x86_64/

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cd $(RUST_DIR) && cargo clean
	rm -rf $(ANDROID_DIR)
	@echo "Clean complete"

# Check Rust code
check:
	cd $(RUST_DIR) && cargo check --all-targets

# Run Rust tests
test:
	cd $(RUST_DIR) && cargo test

# Format Rust code
fmt:
	cd $(RUST_DIR) && cargo fmt

# Lint Rust code
lint:
	cd $(RUST_DIR) && cargo clippy -- -D warnings

# Full rebuild (clean + build)
rebuild: clean all

# Help
help:
	@echo "VoidPad Mobile Build Commands:"
	@echo "  make install-targets  - Install Rust Android targets"
	@echo "  make codegen          - Generate Flutter Rust Bridge bindings"
	@echo "  make android          - Build for all Android ABIs"
	@echo "  make android-arm64    - Build for ARM64 only"
	@echo "  make android-armv7    - Build for ARMv7 only"
	@echo "  make android-x86_64   - Build for x86_64 only (emulators)"
	@echo "  make clean            - Clean build artifacts"
	@echo "  make check            - Check Rust code"
	@echo "  make test             - Run Rust tests"
	@echo "  make fmt              - Format Rust code"
	@echo "  make lint             - Lint Rust code"
	@echo "  make rebuild          - Clean + build all"
