use axum::{Router, routing::get};

use crate::{routes::health, state::AppState};

pub fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .with_state(state)
}
