use axum::http::{HeaderMap, Method};
use bytes::Bytes;
use reqwest::StatusCode;

use crate::cache::{
    memory::{CacheEntry, MemoryCache},
    policy,
};

#[derive(Clone)]
pub struct CacheManager {
    memory: MemoryCache,
}

impl CacheManager {
    pub fn new() -> Self {
        Self {
            memory: MemoryCache::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<CacheEntry> {
        self.memory.get(key)
    }

    pub fn store(
        &self,
        method: &Method,
        key: String,
        status: StatusCode,
        headers: &HeaderMap,
        body: Bytes,
    ) {
        let policy = policy::evaluate(method, status, headers);

        if !policy.cacheable {
            return;
        }

        let header_vec: Vec<(String, String)> = headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        self.memory
            .set(key, status.as_u16(), header_vec, body, policy.ttl);
    }

    pub fn cleanup(&self) -> usize {
        self.memory.cleanup()
    }
}
