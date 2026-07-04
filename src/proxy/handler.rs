use axum::http::header::HeaderValue;
use axum::{
    body::{Body, to_bytes},
    extract::{ConnectInfo, Path, State},
    http::{Method, Request, Response, StatusCode, Uri},
};
use std::net::{IpAddr, SocketAddr};

use crate::{
    cache,
    proxy::client,
    security::{headers, validator},
    state::AppState,
};

pub async fn proxy(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(path): Path<String>,
    request: Request<Body>,
) -> Result<Response<Body>, StatusCode> {
    // Clone these immediately because Request will later be consumed.
    let method: Method = request.method().clone();
    let uri: Uri = request.uri().clone();

    let raw_headers = request.headers();

    // Sanitize headers before forwarding.
    let mut forward_headers = headers::sanitize_request_headers(raw_headers);

    // Add client IP.
    let forwarded_ip =
        HeaderValue::from_str(&addr.ip().to_string()).map_err(|_| StatusCode::BAD_REQUEST)?;

    forward_headers.insert("x-forwarded-for", forwarded_ip);

    // Extract host.
    let host = raw_headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(':').next())
        .ok_or(StatusCode::BAD_REQUEST)?;

    // Validate request.
    validator::validate(&method, host, &uri)?;

    // Rate limiting.
    let ip: IpAddr = addr.ip();

    if !state.rate_limiter.allow(ip) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    // Connection limiting.
    let _permit = state
        .connection_limit
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;

    // Cache key.
    let key = cache::key::build(&method, host, &uri);

    let cacheable_method = matches!(method, Method::GET | Method::HEAD);

    if cacheable_method {
        if let Some(entry) = state.cache.get(&key) {
            let mut builder = Response::builder().status(entry.status);

            for (k, v) in entry.headers {
                builder = builder.header(k, v);
            }

            builder = builder.header("X-Cache", "HIT");

            return builder
                .body(Body::from(entry.body))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
        }
    }

    // Resolve origin.
    let record = state.dns.resolve(host).ok_or(StatusCode::NOT_FOUND)?;

    let query = uri.query().map(|q| format!("?{}", q)).unwrap_or_default();

    let url = format!("{}/{}{}", record.origin.trim_end_matches('/'), path, query);

    // Request body size check.
    let too_large = raw_headers
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok())
        .is_some_and(|len| len > state.config.max_body_size);

    if too_large {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }

    // Read body (this consumes request).
    let body = to_bytes(request.into_body(), state.config.max_body_size)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;

    // Fetch origin.
    let response = client::fetch(
        &state.client,
        method.clone(),
        url,
        forward_headers,
        body.into(),
    )
    .await
    .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let status = response.status();

    let headers = response.headers().clone();

    let headers_vec: Vec<(String, String)> = headers
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();

    // Consumes response.
    let body_bytes = response
        .bytes()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    // Cache if policy allows.
    state
        .cache
        .store(&method, key, status, &headers, body_bytes.clone());

    // Return response.
    let mut builder = Response::builder().status(status);

    for (k, v) in headers_vec {
        builder = builder.header(k, v);
    }

    builder = builder.header("X-Cache", "MISS");

    builder
        .body(Body::from(body_bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
