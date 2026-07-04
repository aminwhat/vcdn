use std::path::Path;

use anyhow::Result;
use figment::{
    Figment,
    providers::{Env, Format, Toml},
};
use serde::{Deserialize, Serialize};

use crate::Environment;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub app: AppConfig,
    pub server: ServerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
    #[serde(default)]
    pub environment: Environment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn load() -> Result<Self> {
        let mut figment = Figment::new().merge(Toml::file("configs/default.toml"));

        if Path::new("configs/local.toml").exists() {
            figment = figment.merge(Toml::file("configs/local.toml"));
        }

        figment = figment.merge(Env::prefixed("VCDN_").split("__"));

        Ok(figment.extract()?)
    }
}
