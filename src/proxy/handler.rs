use axum::http::header::HeaderValue;
use axum::{
    body::{Body, to_bytes},
    extract::{ConnectInfo, Path, State},
    http::{Method, Request, Response, StatusCode},
};
use std::net::{IpAddr, SocketAddr};

use crate::{
    proxy::client,
    security::{headers, validator},
    state::AppState,
};
use futures_util::TryStreamExt;

pub async fn proxy(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(path): Path<String>,
    request: Request<Body>,
) -> Result<Response<Body>, StatusCode> {
    let raw_headers = request.headers();

    // sanitize only for forwarding
    let mut forward_headers = headers::sanitize_request_headers(raw_headers);

    // Add real client IP
    let ip_str = addr.ip().to_string();
    let forwarded_ip = HeaderValue::from_str(&ip_str).map_err(|_| StatusCode::BAD_REQUEST)?;

    forward_headers.insert("x-forwarded-for", forwarded_ip);

    // extract host from RAW headers (trusted for routing only)
    let host = raw_headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(':').next())
        .ok_or(StatusCode::BAD_REQUEST)?;

    // validate request early
    validator::validate(request.method(), host, request.uri())?;

    // rate limit
    let ip: IpAddr = addr.ip();
    if !state.rate_limiter.allow(ip) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    // connection limit
    let _permit = state
        .connection_limit
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;

    // resolve DNS
    let record = state.dns.resolve(host).ok_or(StatusCode::NOT_FOUND)?;

    let query = request
        .uri()
        .query()
        .map(|q| format!("?{}", q))
        .unwrap_or_default();

    let url = format!("{}/{}{}", record.origin.trim_end_matches('/'), path, query);

    let method: Method = request.method().clone();

    // body size pre-check
    let too_large = raw_headers
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok())
        .is_some_and(|len| len > state.config.max_body_size);

    if too_large {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }

    // read body safely
    let body = to_bytes(request.into_body(), state.config.max_body_size)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;

    // fetch origin
    let response = client::fetch(&state.client, method, url, forward_headers, body.into())
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let status = response.status();

    let mut builder = Response::builder().status(status);

    // sanitize response headers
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
