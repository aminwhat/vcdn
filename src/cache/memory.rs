use bytes::Bytes;
use dashmap::DashMap;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct CacheEntry {
    pub body: Bytes,
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub expires_at: Instant,
}

#[derive(Clone)]
pub struct MemoryCache {
    inner: Arc<DashMap<String, CacheEntry>>,
}

impl MemoryCache {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(DashMap::new()),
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

    pub fn set(
        &self,
        key: String,
        status: u16,
        headers: Vec<(String, String)>,
        body: Bytes,
        ttl: Duration,
    ) {
        let entry = CacheEntry {
            body,
            status,
            headers,
            expires_at: Instant::now() + ttl,
        };

        self.inner.insert(key, entry);
    }

    pub fn cleanup(&self) -> usize {
        let before = self.inner.len();

        let now = Instant::now();

        self.inner.retain(|_, entry| entry.expires_at > now);

        before - self.inner.len()
    }
}
