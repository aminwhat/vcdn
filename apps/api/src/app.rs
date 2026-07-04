use axum::Router;

use crate::{health, state::AppState};

pub fn create_app(state: AppState) -> Router {
    Router::new().merge(health::routes::routes()).with_state(state)
}
