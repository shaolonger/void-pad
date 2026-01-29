#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn test_app_state_creation() {
        let state = AppState::default();
        let session = state.session.lock().unwrap();
        // Just verify it can be created
        assert!(matches!(session.state(), SessionState::Idle));
    }

    #[test]
    fn test_session_state_response_serialization() {
        let response = SessionStateResponse {
            state: "idle".to_string(),
            vault_path: None,
        };
        
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("idle"));
    }

    #[test]
    fn test_api_response_ok_serialization() {
        let ok_response: ApiResponse<String> = ApiResponse::Ok { data: "test".to_string() };
        let json = serde_json::to_string(&ok_response).unwrap();
        assert!(json.contains("test"));
        assert!(json.contains("ok"));
    }

    #[test]
    fn test_api_response_error_serialization() {
        let err_response: ApiResponse<String> = ApiResponse::Error { message: "error message".to_string() };
        let json = serde_json::to_string(&err_response).unwrap();
        assert!(json.contains("error message"));
        assert!(json.contains("error"));
    }

    #[test]
    fn test_from_trait_ok() {
        let result: Result<String, ApiError> = Ok("success".to_string());
        let response: ApiResponse<String> = result.into();
        
        match response {
            ApiResponse::Ok { data } => assert_eq!(data, "success"),
            ApiResponse::Error { .. } => panic!("Expected Ok"),
        }
    }

    #[test]
    fn test_from_trait_error() {
        let result: Result<String, ApiError> = Err(ApiError::VaultNotFound);
        let response: ApiResponse<String> = result.into();
        
        match response {
            ApiResponse::Error { message } => {
                // ApiError::Display shows "Vault file not found"
                assert!(message.contains("Vault") || message.contains("not found"));
            },
            ApiResponse::Ok { .. } => panic!("Expected Error"),
        }
    }
}
