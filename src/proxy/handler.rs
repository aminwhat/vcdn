use axum::{
    body::{Body, to_bytes},
    extract::{Path, State},
    http::{HeaderMap, Method, Request, Response, StatusCode},
};

use crate::{proxy::client, state::AppState};

pub async fn proxy(
    State(state): State<AppState>,
    Path(path): Path<String>,
    request: Request<Body>,
) -> Result<Response<Body>, StatusCode> {
    let host = request
        .headers()
        .get("host")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(':').next())
        .ok_or(StatusCode::BAD_REQUEST)?;

    let record = state.dns.resolve(host).ok_or(StatusCode::NOT_FOUND)?;

    let query = request
        .uri()
        .query()
        .map(|q| format!("?{}", q))
        .unwrap_or_default();

    let url = format!("{}/{}{}", record.origin.trim_end_matches('/'), path, query);

    let method: Method = request.method().clone();

    let headers: HeaderMap = request.headers().clone();

    let body = to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let origin = client::fetch(&state.client, method, url, headers, body)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let mut builder = Response::builder().status(origin.status);

    for (name, value) in &origin.headers {
        builder = builder.header(name, value);
    }

    Ok(builder.body(Body::from(origin.body)).unwrap())
}
