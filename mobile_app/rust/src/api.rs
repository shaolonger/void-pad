use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::{Arc, Mutex};
use voidpad_core::{Session, SessionConfig, SessionState};
use serde::{Serialize, Deserialize};

/// Global session state
static SESSION: once_cell::sync::Lazy<Arc<Mutex<Option<Session>>>> =
    once_cell::sync::Lazy::new(|| Arc::new(Mutex::new(None)));

/// FFI-safe result type (JSON string)
type FfiResult = *mut c_char;

/// Convert Rust string to C string (caller must free)
fn to_c_string(s: String) -> *mut c_char {
    CString::new(s).unwrap().into_raw()
}

/// Convert C string to Rust string
unsafe fn from_c_string(s: *const c_char) -> String {
    CStr::from_ptr(s).to_string_lossy().into_owned()
}

/// Result wrapper for FFI
#[derive(Serialize, Deserialize)]
struct ApiResult<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T: Serialize> ApiResult<T> {
    fn ok(data: T) -> Self {
        Self { success: true, data: Some(data), error: None }
    }
    
    fn err(error: String) -> Self {
        Self { success: false, data: None, error: Some(error) }
    }
    
    fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}

/// Session state for FFI
#[derive(Serialize, Deserialize)]
struct FfiSessionState {
    is_unlocked: bool,
    vault_path: Option<String>,
    entry_count: usize,
}

/// Entry data for FFI
#[derive(Serialize, Deserialize)]
struct EntryData {
    id: String,
    title: String,
    content: String,
    created_at: i64,
    modified_at: i64,
}

/// Create a new vault
#[no_mangle]
pub extern "C" fn voidpad_create_vault(
    vault_path: *const c_char,
    password: *const c_char,
) -> FfiResult {
    let result = (|| {
        let vault_path = unsafe { from_c_string(vault_path) };
        let password = unsafe { from_c_string(password) };
        
        let config = SessionConfig {
            auto_lock_timeout: 300,
            duress_mode_enabled: false,
            platform: voidpad_core::api::validation::Platform::Mobile,
        };
        
        let session = Session::with_config(config);
        session.create_vault(&vault_path, &password)
            .map_err(|e| e.to_string())?;
        
        let mut guard = SESSION.lock().unwrap();
        *guard = Some(session);
        
        Ok(())
    })();
    
    let response: ApiResult<()> = match result {
        Ok(_) => ApiResult::ok(()),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// Open an existing vault and unlock it
#[no_mangle]
pub extern "C" fn voidpad_open_vault(
    vault_path: *const c_char,
    password: *const c_char,
) -> FfiResult {
    let result = (|| {
        let vault_path = unsafe { from_c_string(vault_path) };
        let password = unsafe { from_c_string(password) };
        
        let config = SessionConfig {
            auto_lock_timeout: 300,
            duress_mode_enabled: false,
            platform: voidpad_core::api::validation::Platform::Mobile,
        };
        
        let session = Session::with_config(config);
        session.open_vault(&vault_path)
            .map_err(|e| e.to_string())?;
        session.unlock(&password)
            .map_err(|e| e.to_string())?;
        
        let mut guard = SESSION.lock().unwrap();
        *guard = Some(session);
        
        Ok(())
    })();
    
    let response: ApiResult<()> = match result {
        Ok(_) => ApiResult::ok(()),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// Lock the vault
#[no_mangle]
pub extern "C" fn voidpad_lock_vault() -> FfiResult {
    let result = (|| {
        let guard = SESSION.lock().unwrap();
        if let Some(session) = guard.as_ref() {
            session.lock().map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("No vault is open".to_string())
        }
    })();
    
    let response: ApiResult<()> = match result {
        Ok(_) => ApiResult::ok(()),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// Get session state
#[no_mangle]
pub extern "C" fn voidpad_get_session_state() -> FfiResult {
    let result: Result<FfiSessionState, String> = (|| {
        let guard = SESSION.lock().unwrap();
        if let Some(session) = guard.as_ref() {
            let state = session.state();
            let entry_count = if state == SessionState::Unlocked {
                session.entry_count().unwrap_or(0)
            } else {
                0
            };
            Ok(FfiSessionState {
                is_unlocked: state == SessionState::Unlocked,
                vault_path: session.vault_path().map(|p| p.to_string_lossy().to_string()),
                entry_count,
            })
        } else {
            Ok(FfiSessionState {
                is_unlocked: false,
                vault_path: None,
                entry_count: 0,
            })
        }
    })();
    
    let response: ApiResult<FfiSessionState> = match result {
        Ok(state) => ApiResult::ok(state),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// List all entries
#[no_mangle]
pub extern "C" fn voidpad_list_entries() -> FfiResult {
    let result: Result<Vec<EntryData>, String> = (|| {
        let guard = SESSION.lock().unwrap();
        if let Some(session) = guard.as_ref() {
            let entries = session.list_entries()
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|(id, title, _entry_type, created_at, modified_at)| EntryData {
                    id: id.to_string(),
                    title,
                    content: String::new(), // Don't load content for list view
                    created_at,
                    modified_at,
                })
                .collect();
            Ok(entries)
        } else {
            Err("No vault is open".to_string())
        }
    })();
    
    let response: ApiResult<Vec<EntryData>> = match result {
        Ok(entries) => ApiResult::ok(entries),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// Create a new entry
#[no_mangle]
pub extern "C" fn voidpad_create_entry(
    title: *const c_char,
    content: *const c_char,
) -> FfiResult {
    let result: Result<String, String> = (|| {
        let title = unsafe { from_c_string(title) };
        let content = unsafe { from_c_string(content) };
        
        let guard = SESSION.lock().unwrap();
        if let Some(session) = guard.as_ref() {
            let entry_id = session.create_entry(title, content)
                .map_err(|e| e.to_string())?;
            Ok(entry_id.to_string())
        } else {
            Err("No vault is open".to_string())
        }
    })();
    
    let response: ApiResult<String> = match result {
        Ok(id) => ApiResult::ok(id),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// Get entry content by ID
#[no_mangle]
pub extern "C" fn voidpad_get_entry(
    id: *const c_char,
) -> FfiResult {
    let result: Result<EntryData, String> = (|| {
        let id_str = unsafe { from_c_string(id) };
        let id = uuid::Uuid::parse_str(&id_str)
            .map_err(|e| format!("Invalid UUID: {}", e))?;
        
        let guard = SESSION.lock().unwrap();
        if let Some(session) = guard.as_ref() {
            let entries = session.list_entries()
                .map_err(|e| e.to_string())?;
            
            let entry = entries.iter()
                .find(|(eid, _, _, _, _)| *eid == id)
                .ok_or("Entry not found".to_string())?;
            
            let content_bytes = session.read_entry(&id)
                .map_err(|e| e.to_string())?;
            let content = String::from_utf8(content_bytes)
                .map_err(|e| format!("Invalid UTF-8: {}", e))?;
            
            Ok(EntryData {
                id: entry.0.to_string(),
                title: entry.1.clone(),
                content,
                created_at: entry.3,
                modified_at: entry.4,
            })
        } else {
            Err("No vault is open".to_string())
        }
    })();
    
    let response: ApiResult<EntryData> = match result {
        Ok(entry) => ApiResult::ok(entry),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// Delete an entry by ID
#[no_mangle]
pub extern "C" fn voidpad_delete_entry(
    id: *const c_char,
) -> FfiResult {
    let result: Result<(), String> = (|| {
        let id_str = unsafe { from_c_string(id) };
        let id = uuid::Uuid::parse_str(&id_str)
            .map_err(|e| format!("Invalid UUID: {}", e))?;
        
        let guard = SESSION.lock().unwrap();
        if let Some(session) = guard.as_ref() {
            session.delete_entry(&id)
                .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("No vault is open".to_string())
        }
    })();
    
    let response: ApiResult<()> = match result {
        Ok(_) => ApiResult::ok(()),
        Err(e) => ApiResult::err(e),
    };
    
    to_c_string(response.to_json())
}

/// Free a C string allocated by Rust
#[no_mangle]
pub extern "C" fn voidpad_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe {
            let _ = CString::from_raw(s);
        }
    }
}

