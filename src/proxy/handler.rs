use axum::{
    body::{Body, to_bytes},
    extract::{Path, State},
    http::{HeaderMap, Method, Request, Response, StatusCode},
};
use futures_util::TryStreamExt;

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

    let response = client::fetch(&state.client, method, url, headers, body.into())
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let status = response.status();

    let mut builder = Response::builder().status(status);

    for (name, value) in response.headers() {
        builder = builder.header(name, value);
    }

    let stream = response.bytes_stream();

    let body = Body::from_stream(stream.map_err(std::io::Error::other));

    Ok(builder.body(body).unwrap())
}
