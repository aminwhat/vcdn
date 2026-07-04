use axum::{Router, routing::get};

use crate::{
    routes::{health, resolve},
    state::AppState,
};

pub fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/", get(resolve::resolve))
        .with_state(state)
}
