use axum::http::HeaderMap;

/// Hop-by-hop headers defined by HTTP spec.
/// These must NOT be forwarded by proxies.
const HOP_BY_HOP_HEADERS: [&str; 7] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "transfer-encoding",
    "te",
    "trailer",
    "upgrade",
];

pub fn sanitize_request_headers(headers: &HeaderMap) -> HeaderMap {
    let mut cleaned = HeaderMap::new();

    for (name, value) in headers.iter() {
        let name_str = name.as_str().to_ascii_lowercase();

        if HOP_BY_HOP_HEADERS.contains(&name_str.as_str()) {
            continue;
        }

        cleaned.insert(name.clone(), value.clone());
    }

    cleaned
}

pub fn sanitize_response_headers(headers: &HeaderMap) -> HeaderMap {
    let mut cleaned = HeaderMap::new();

    for (name, value) in headers.iter() {
        let name_str = name.as_str().to_ascii_lowercase();

        if HOP_BY_HOP_HEADERS.contains(&name_str.as_str()) {
            continue;
        }

        cleaned.insert(name.clone(), value.clone());
    }

    cleaned
}
