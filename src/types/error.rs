use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(thiserror::Error, Debug)]
pub enum CustomError {
    #[error("Missing credentials")]
    MissingCredentials,
    #[error("Wrong credentials")]
    WrongCredentials,
    #[error("Error during token creation")]
    TokenCreation,
    #[error("Invalid token")]
    InvalidToken,
    #[error("Token expired")]
    TokenExpired,
}

impl IntoResponse for CustomError {
    fn into_response(self) -> Response {
        let (status, err_msg) = match self {
            CustomError::MissingCredentials => {
                (StatusCode::BAD_REQUEST, "Missing credentials".to_string())
            }
            CustomError::WrongCredentials => {
                (StatusCode::UNAUTHORIZED, "Wrong credentials".to_string())
            }
            CustomError::TokenCreation => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "RefreshToken creation error".to_string(),
            ),
            CustomError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid token".to_string()),
            CustomError::TokenExpired => (StatusCode::UNAUTHORIZED, "Token is expired".to_string()),
        };

        let body = Json(json!({
            "error": err_msg
        }));

        (status, body).into_response()
    }
}
