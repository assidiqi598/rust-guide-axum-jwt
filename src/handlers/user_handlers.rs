use axum::Json;

use crate::{
    dtos::user_dto::GetUserDto,
    types::{claims::Claims, error::CustomError},
};

// We pass the claims as param to indicate that
// this handler/route is protected
pub async fn get_user(claims: Claims) -> Result<Json<GetUserDto>, CustomError> {
    Ok(Json(GetUserDto {
        id: claims.sub,
        email: "spec@rustacean.com".to_owned(),
        username: "Specter Rust".to_owned(),
        info: "Hi, I'm Rustacean 🦀".to_owned(),
    }))
}
