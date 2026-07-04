use std::time::Duration;

use axum::http::HeaderMap;

pub fn cache_ttl(headers: &HeaderMap) -> Option<Duration> {
    let value = headers
        .get("cache-control")?
        .to_str()
        .ok()?
        .to_ascii_lowercase();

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

    // default TTL
    Some(Duration::from_secs(60))
}
