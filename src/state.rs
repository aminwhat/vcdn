use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;

use crate::{config::Config, dns::manager::DnsManager, security::rate_limit::RateLimiter};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub dns: Arc<DnsManager>,
    pub client: Client,
    pub rate_limiter: RateLimiter,
}

impl AppState {
    pub fn new(config: Config, dns: DnsManager) -> Self {
        let client = Client::builder()
            .user_agent("vcdn/0.1")
            .connect_timeout(Duration::from_secs(config.origin_timeout))
            .timeout(Duration::from_secs(config.request_timeout))
            .build()
            .expect("failed to build client");

        let rate_limiter = RateLimiter::new(100, 20); // burst=100, refill=20/sec

        Self {
            config: Arc::new(config),
            dns: Arc::new(dns),
            client,
            rate_limiter,
        }
    }
}
