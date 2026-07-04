use dashmap::DashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct RateLimiter {
    inner: DashMap<IpAddr, Bucket>,
    capacity: u32,
    refill_per_sec: u32,
}

#[derive(Clone)]
struct Bucket {
    tokens: f64,
    last_refill: Instant,
}

impl RateLimiter {
    pub fn new(capacity: u32, refill_per_sec: u32) -> Self {
        Self {
            inner: DashMap::new(),
            capacity,
            refill_per_sec,
        }
    }

    pub fn allow(&self, ip: IpAddr) -> bool {
        let mut bucket = self.inner.entry(ip).or_insert(Bucket {
            tokens: self.capacity as f64,
            last_refill: Instant::now(),
        });

        let now = Instant::now();
        let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();

        // refill tokens
        let refill = elapsed * self.refill_per_sec as f64;
        bucket.tokens = (bucket.tokens + refill).min(self.capacity as f64);
        bucket.last_refill = now;

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}
