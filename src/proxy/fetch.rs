use axum::{
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, Method, Response, StatusCode},
};

use crate::state::AppState;

pub async fn proxy(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Path(path): Path<String>,
) -> Result<Response<Body>, StatusCode> {
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(':').next())
        .ok_or(StatusCode::BAD_REQUEST)?;

    let record = state.dns.resolve(host).ok_or(StatusCode::NOT_FOUND)?;

    let url = format!("{}/{}", record.origin.trim_end_matches('/'), path);

    println!("{} {}", method, url);

    let response = state
        .client
        .get(url)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let status = response.status();

    let bytes = response
        .bytes()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    Ok(Response::builder()
        .status(status)
        .body(Body::from(bytes))
        .unwrap())
}
