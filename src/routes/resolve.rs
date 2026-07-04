use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
pub struct ResolveResponse {
    host: String,
    origin: String,
}

pub async fn resolve(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ResolveResponse>, StatusCode> {
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(':').next())
        .ok_or(StatusCode::BAD_REQUEST)?;

    let record = state.dns.resolve(host).ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(ResolveResponse {
        host: record.host.clone(),
        origin: record.origin.clone(),
    }))
}
