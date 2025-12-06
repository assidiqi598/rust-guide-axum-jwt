use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    handlers::{auth_handlers::login, user_handlers::get_user},
    types::app_state::AppState,
};
use std::sync::Arc;

pub fn create_router(app_state: Arc<AppState>) -> Router {
    let auth_routes = Router::new().route("/login", post(login));
    let user_routes = Router::new().route("/get", get(get_user));

    Router::new()
        .route("/", get(|| async { "Auth Service Running 🚀" }))
        .nest("/auth", auth_routes)
        .nest("/user", user_routes)
        .with_state(app_state)
}
