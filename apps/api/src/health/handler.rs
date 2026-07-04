use serde::Serialize;

use crate::{error::ApiResult, response::ApiResponse};

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
}

pub async fn health() -> ApiResult<impl axum::response::IntoResponse> {
    Ok(ApiResponse::ok(HealthResponse {
        status: "ok",
        service: "vcdn-api",
        version: env!("CARGO_PKG_VERSION"),
    }))
}
