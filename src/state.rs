use std::sync::Arc;

use crate::{config::Config, dns::manager::DnsManager};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub dns: Arc<DnsManager>,
}

impl AppState {
    pub fn new(config: Config, dns: DnsManager) -> Self {
        Self {
            config: Arc::new(config),
            dns: Arc::new(dns),
        }
    }
}
