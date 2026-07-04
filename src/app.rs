use axum::{
    Router,
    routing::{any, get},
};

use crate::{proxy::handler, routes::health, state::AppState};

pub fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/{*path}", any(handler::proxy))
        .with_state(state)
}
