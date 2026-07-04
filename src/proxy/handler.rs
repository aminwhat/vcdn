use axum::{
    body::{Body, to_bytes},
    extract::{Path, State},
    http::{HeaderMap, Method, Request, Response, StatusCode},
};
use futures_util::TryStreamExt;

use crate::{
    proxy::client,
    security::{headers, validator},
    state::AppState,
};
use axum::extract::ConnectInfo;
use std::net::IpAddr;
use std::net::SocketAddr;

const MAX_BODY_SIZE: usize = 16 * 1024 * 1024; // 16 MB

pub async fn proxy(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(path): Path<String>,
    request: Request<Body>,
) -> Result<Response<Body>, StatusCode> {
    let headers = headers::sanitize_request_headers(request.headers());

    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(':').next())
        .ok_or(StatusCode::BAD_REQUEST)?;

    // Validate the incoming request before doing any work.
    validator::validate(request.method(), host, request.uri())?;

    let ip: IpAddr = addr.ip();
    if !state.rate_limiter.allow(ip) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    let _permit = state
        .connection_limit
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;

    let record = state.dns.resolve(host).ok_or(StatusCode::NOT_FOUND)?;

    let query = request
        .uri()
        .query()
        .map(|q| format!("?{}", q))
        .unwrap_or_default();

    let url = format!("{}/{}{}", record.origin.trim_end_matches('/'), path, query);

    let method: Method = request.method().clone();

    // Clone headers for forwarding (will be sanitized in the next phase).
    let headers: HeaderMap = headers.clone();

    // Read the request body with a maximum allowed size.
    let body = to_bytes(request.into_body(), MAX_BODY_SIZE)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;

    let response = client::fetch(&state.client, method, url, headers, body.into())
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let status = response.status();

    let mut builder = Response::builder().status(status);

    // Copy response headers (will also be sanitized later).
    let cleaned_headers = headers::sanitize_response_headers(response.headers());

    for (name, value) in cleaned_headers.iter() {
        builder = builder.header(name, value);
    }

    let stream = response.bytes_stream();

    let body = Body::from_stream(stream.map_err(std::io::Error::other));

    builder
        .body(body)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
