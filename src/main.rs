mod dtos {
    pub mod auth_dto;
    pub mod user_dto;
}
mod handlers {
    pub mod auth_handlers;
    pub mod user_handlers;
}
mod routes;
mod types {
    pub mod app_state;
    pub mod claims;
    pub mod error;
    pub mod keys;
}
mod services {
    pub mod auth_service;
}
mod utils {
    pub mod datetime;
}

use axum::{
    extract::Request,
    http::{
        HeaderValue, Method,
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    },
};
use dotenvy::dotenv;
use routes::create_router;
use std::{env::var, sync::Arc};
use tower_http::{
    classify::{ServerErrorsAsFailures, SharedClassifier},
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnRequest, DefaultOnResponse, MakeSpan, TraceLayer},
};
use tracing::Span;
use tracing_subscriber::{fmt, layer::SubscriberExt, registry, util::SubscriberInitExt};

use crate::{services::auth_service::AuthService, types::app_state::AppState};

#[tokio::main]
async fn main() {
    dotenv().ok(); // Load environment variables from .env file
    init_tracing();

    let frontend = var("FRONTEND_URL").expect("FRONTEND_URL missing");

    let cors = CorsLayer::new()
        .allow_origin(frontend.parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_credentials(true)
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE]);

    let app = create_router(Arc::new(AppState {
        auth_service: AuthService::new(),
    }))
    .layer(cors) // Apply cors
    .layer(init_req_tracer()) // Initialize the request tracer for logging
    .layer(PropagateRequestIdLayer::x_request_id()) // Propagate request ids from requests to responses
    .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid)); // Set request id headers and extensions on requests

    // Note: the stack of layers above ⬆ are excuted from bottom to top

    let port = var("BFF_PORT").expect("BFF_PORT is not set");

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .unwrap();

    tracing::info!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        // Prevents shutdown before current processed requests are done
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c().await.unwrap();
    tracing::warn!("Shutdown signal received!");
}

/// Initialize tracing for logging activity
fn init_tracing() {
    let fmt_layer = fmt::layer()
        .json()
        .with_current_span(true)
        .with_span_list(false)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_target(false)
        .with_ansi(false)
        .with_timer(fmt::time::UtcTime::rfc_3339());

    registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                format!("{}=debug,tower_http=info", env!("CARGO_CRATE_NAME")).into()
            }),
        )
        .with(fmt_layer)
        .init();
}

/// Initialize logging for request
fn init_req_tracer()
-> TraceLayer<SharedClassifier<ServerErrorsAsFailures>, MakeSpanWithRequestId, DefaultOnRequest> {
    TraceLayer::new_for_http()
        .make_span_with(MakeSpanWithRequestId)
        .on_response(DefaultOnResponse::new().level(tracing::Level::INFO))
}

#[derive(Clone)]
struct MakeSpanWithRequestId;

impl<B> MakeSpan<B> for MakeSpanWithRequestId {
    /// Make custom span especially by including the request id
    fn make_span(&mut self, request: &Request<B>) -> Span {
        let req_id = request
            .headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("-");

        tracing::info_span!(
            "request",
            method = %request.method(),
            path = %request.uri().path(),
            request_id = %req_id
        )
    }
}
