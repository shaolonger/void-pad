//! Tauri IPC Commands for VoidPad Desktop
//!
//! This module provides the command interface between the frontend and
//! the Rust backend, wrapping the voidpad_core API.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;
use voidpad_core::{ApiError, Session, SessionConfig, SessionState};
use voidpad_core::api::validation::Platform;

/// Shared state for the session
pub struct AppState {
    pub session: Mutex<Session>,
}

impl Default for AppState {
    fn default() -> Self {
        let config = SessionConfig {
            auto_lock_timeout: 300, // 5 minutes
            duress_mode_enabled: false,
            platform: Platform::Desktop,
        };
        Self {
            session: Mutex::new(Session::with_config(config)),
        }
    }
}

/// Session state response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStateResponse {
    pub state: String,
    pub vault_path: Option<String>,
}

/// Generic API response
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum ApiResponse<T> {
    #[serde(rename = "ok")]
    Ok { data: T },
    #[serde(rename = "error")]
    Error { message: String },
}

impl<T> From<Result<T, ApiError>> for ApiResponse<T>
where
    T: Serialize,
{
    fn from(result: Result<T, ApiError>) -> Self {
        match result {
            Ok(data) => ApiResponse::Ok { data },
            Err(e) => ApiResponse::Error {
                message: e.to_string(),
            },
        }
    }
}

/// Get current session state
#[tauri::command]
pub fn get_session_state(state: State<AppState>) -> ApiResponse<SessionStateResponse> {
    let session = state.session.lock().unwrap();
    let session_state = session.state();
    
    let state_str = match session_state {
        SessionState::Idle => "idle",
        SessionState::Locked => "locked",
        SessionState::Unlocked => "unlocked",
    }.to_string();
    
    let vault_path = session.vault_path().map(|p| p.display().to_string());
    
    ApiResponse::Ok {
        data: SessionStateResponse {
            state: state_str,
            vault_path,
        },
    }
}

/// Create a new vault
#[tauri::command]
pub fn create_vault(
    path: String,
    password: String,
    state: State<AppState>,
) -> ApiResponse<()> {
    let session = state.session.lock().unwrap();
    session.create_vault(&path, &password).into()
}

/// Open an existing vault
#[tauri::command]
pub fn open_vault(path: String, state: State<AppState>) -> ApiResponse<()> {
    let session = state.session.lock().unwrap();
    session.open_vault(&path).into()
}

/// Unlock the vault
#[tauri::command]
pub fn unlock_vault(password: String, state: State<AppState>) -> ApiResponse<()> {
    let session = state.session.lock().unwrap();
    session.unlock(&password).into()
}

/// Lock the vault
#[tauri::command]
pub fn lock_vault(state: State<AppState>) -> ApiResponse<()> {
    let session = state.session.lock().unwrap();
    session.lock().into()
}

/// Close the vault
#[tauri::command]
pub fn close_vault(state: State<AppState>) -> ApiResponse<()> {
    let session = state.session.lock().unwrap();
    session.close().into()
}

/// Update activity timestamp
#[tauri::command]
pub fn update_activity(state: State<AppState>) -> ApiResponse<()> {
    let session = state.session.lock().unwrap();
    session.update_activity();
    ApiResponse::Ok { data: () }
}

/// Check auto-lock (returns true if vault was locked)
#[tauri::command]
pub fn check_auto_lock(state: State<AppState>) -> ApiResponse<bool> {
    let session = state.session.lock().unwrap();
    session.check_auto_lock().into()
}

#[cfg(test)]
mod inline_tests {
    use super::*;

    #[test]
    fn test_app_state_default() {
        let state = AppState::default();
        let session = state.session.lock().unwrap();
        assert_eq!(session.state(), SessionState::Idle);
    }

    #[test]
    fn test_session_state_response() {
        let response = SessionStateResponse {
            state: "idle".to_string(),
            vault_path: None,
        };
        assert_eq!(response.state, "idle");
        assert!(response.vault_path.is_none());
    }
}

#[cfg(test)]
mod tests;
