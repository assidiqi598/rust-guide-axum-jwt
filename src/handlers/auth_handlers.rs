use std::sync::Arc;

use axum::{Json, extract::State};

use crate::{
    dtos::auth_dto::{AuthResDto, LoginReqDto},
    types::{app_state::AppState, error::CustomError},
};

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginReqDto>,
) -> Result<Json<AuthResDto>, CustomError> {
    if payload.email.is_empty() || !payload.email.contains("@") || payload.password.len() < 8 {
        return Err(CustomError::MissingCredentials);
    }

    // Get user by email address (we will not cover it in this article)

    // Match the password (we will not cover it in this article)

    if payload.email == "spec@rustacean.com" && payload.password == "hello Rustacean" {
        let tokens = state.auth_service.generate_tokens("1a2b3c4d5e6f7g8h9i")?;

        return Ok(Json(tokens));
    }

    Err(CustomError::WrongCredentials)
}
