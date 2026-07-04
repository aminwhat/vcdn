use std::sync::Arc;

use reqwest::Client;

use crate::{config::Config, dns::manager::DnsManager};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub dns: Arc<DnsManager>,
    pub client: Client,
}

impl AppState {
    pub fn new(config: Config, dns: DnsManager) -> Self {
        let client = Client::builder()
            .user_agent("vcdn/0.1")
            .build()
            .expect("failed to build reqwest client");

        Self {
            config: Arc::new(config),
            dns: Arc::new(dns),
            client,
        }
    }
}
