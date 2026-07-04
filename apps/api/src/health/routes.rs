use axum::{Router, routing::get};

use crate::state::AppState;

use super::handler;

pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(handler::health))
}
