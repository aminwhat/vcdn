use bytes::Bytes;
use dashmap::DashMap;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct CacheEntry {
    pub body: Bytes,
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub expires_at: Instant,
}

#[derive(Clone)]
pub struct MemoryCache {
    inner: DashMap<String, CacheEntry>,
    ttl: Duration,
}

impl MemoryCache {
    pub fn new(ttl_secs: u64) -> Self {
        Self {
            inner: DashMap::new(),
            ttl: Duration::from_secs(ttl_secs),
        }
    }

    pub fn get(&self, key: &str) -> Option<CacheEntry> {
        let entry = self.inner.get(key)?;

        if Instant::now() > entry.expires_at {
            drop(entry);
            self.inner.remove(key);
            return None;
        }

        Some(entry.clone())
    }

    pub fn set(&self, key: String, status: u16, headers: Vec<(String, String)>, body: Bytes) {
        let entry = CacheEntry {
            body,
            status,
            headers,
            expires_at: Instant::now() + self.ttl,
        };

        self.inner.insert(key, entry);
    }
}
