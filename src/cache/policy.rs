use std::time::Duration;

use axum::http::{HeaderMap, Method};
use reqwest::StatusCode;

pub struct CachePolicy {
    pub cacheable: bool,
    pub ttl: Duration,
}

pub fn evaluate(method: &Method, status: StatusCode, headers: &HeaderMap) -> CachePolicy {
    // Only cache GET and HEAD
    if *method != Method::GET && *method != Method::HEAD {
        return CachePolicy {
            cacheable: false,
            ttl: Duration::ZERO,
        };
    }

    // Only cache successful responses
    if !status.is_success() {
        return CachePolicy {
            cacheable: false,
            ttl: Duration::ZERO,
        };
    }

    let ttl = cache_ttl(headers);

    CachePolicy {
        cacheable: ttl.is_some(),
        ttl: ttl.unwrap_or(Duration::ZERO),
    }
}

fn cache_ttl(headers: &HeaderMap) -> Option<Duration> {
    let value = headers
        .get("cache-control")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_ascii_lowercase());

    let Some(value) = value else {
        // Default TTL when no Cache-Control exists
        return Some(Duration::from_secs(60));
    };

    if value.contains("no-store") {
        return None;
    }

    if value.contains("private") {
        return None;
    }

    for part in value.split(',') {
        let part = part.trim();

        if let Some(age) = part.strip_prefix("max-age=") {
            if let Ok(sec) = age.parse::<u64>() {
                return Some(Duration::from_secs(sec));
            }
        }
    }

    Some(Duration::from_secs(60))
}
