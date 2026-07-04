use std::{fs, path::Path};

use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub port: u16,

    pub cache_dir: String,

    pub request_timeout: u64,

    pub origin_timeout: u64,

    pub rate_limit: u64,

    pub api_key: String,

    pub blocked_ips: Vec<String>,

    pub blocked_agents: Vec<String>,

    pub max_body_size: usize,
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        Ok(toml::from_str(&content)?)
    }
}
