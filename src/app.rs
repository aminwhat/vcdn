use axum::{
    Router,
    routing::{any, get},
};

use crate::{proxy::fetch, routes::health, state::AppState};

pub fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/{*path}", any(fetch::proxy))
        .with_state(state)
}
