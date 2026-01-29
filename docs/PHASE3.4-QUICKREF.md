# Phase 3.4 Mobile App - Quick Reference

## Running the App

```powershell
cd C:\works\github\void-pad\mobile_app
flutter run
```

## Testing Functions

### 1. Create Vault
1. Launch app
2. Tap "Create New Vault"
3. Enter password (8+ chars), confirm
4. Save as `test.vpad`
5. ✅ Should unlock automatically

### 2. Open Vault
1. Tap "Open Existing Vault"
2. Select `.vpad` file
3. Enter password
4. ✅ Should unlock

### 3. Lock/Unlock
- Tap lock icon (when unlocked)
- Tap "Unlock" button, enter password
- ✅ State changes visible

### 4. View Entries
- Tap "View Entries" (when unlocked)
- ✅ Shows empty list (backend stub)

### 5. Create Entry
- Tap FAB (+)
- Enter title + content
- Tap save
- ⚠️ Shows error "not yet implemented" (expected)

## What Works ✅

- ✅ Create vault with `.vpad` extension
- ✅ Open vault with `.vpad` extension  
- ✅ Lock/unlock vault
- ✅ Password validation (8+ chars)
- ✅ Entry list UI
- ✅ Entry editor UI
- ✅ File picker integration

## What's Stubbed ⚠️

- ⚠️ List entries (returns empty array)
- ⚠️ Create entry (returns error)
- ⚠️ Edit entry (UI only)
- ⚠️ Delete entry (UI only)

## What's Missing ❌

- ❌ Entry backend (needs Session API methods)
- ❌ Auto-lock timer (needs frontend wiring)

## Critical Fix Confirmed

**Issue**: "Vault file must have .vault extension" error  
**Status**: ✅ **FIXED** - Terminal logs show `.vpad` files load without errors  
**Evidence**: File picker successfully loaded `my_vault.vpad` at 3:56 AM  

## Native Libraries

**Location**: `android/app/src/main/jniLibs/`  
**Architectures**: arm64-v8a, armeabi-v7a, x86_64  
**Last Built**: 3:56 AM (with .vpad fix)  

## Rebuild Commands

```powershell
# Clean build cache
cd C:\works\github\void-pad\mobile_app
flutter clean

# Rebuild native libraries
cd C:\works\github\void-pad\mobile_app\rust
cargo ndk -t x86_64 -t arm64-v8a -t armeabi-v7a build --release

# Copy to Android project
Copy-Item target\x86_64-linux-android\release\libvoidpad_mobile_bridge.so ..\android\app\src\main\jniLibs\x86_64\
Copy-Item target\aarch64-linux-android\release\libvoidpad_mobile_bridge.so ..\android\app\src\main\jniLibs\arm64-v8a\
Copy-Item target\armv7-linux-androideabi\release\libvoidpad_mobile_bridge.so ..\android\app\src\main\jniLibs\armeabi-v7a\
```

## Debugging

**Hot Reload**: Type `r` in terminal  
**Hot Restart**: Type `R` in terminal  
**Quit**: Type `q` in terminal  

**Check Terminal Logs**: Look for:
- `I/flutter (PID):` - Flutter debug prints
- `E/flutter (PID):` - Flutter errors
- File picker operations
- Validation errors

## Next Implementation: Entry Backend

**File**: `src/api/session.rs`  
**Add Methods**:
```rust
pub fn list_entries(&self) -> ApiResult<Vec<EntryMetadata>>
pub fn create_entry(&mut self, title: String, content: String) -> ApiResult<String>
pub fn get_entry(&self, id: &str) -> ApiResult<Entry>
pub fn update_entry(&mut self, id: &str, title: String, content: String) -> ApiResult<()>
pub fn delete_entry(&mut self, id: &str) -> ApiResult<()>
```

**Then Update**: `mobile_app/rust/src/api.rs` to call these methods instead of stubs

## Phase Completion: 85%

**Remaining**: Entry CRUD backend + Auto-lock timer = ~3 hours
