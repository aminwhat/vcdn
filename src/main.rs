mod app;
mod config;
mod routes;
mod state;

mod cache;
mod dns;
mod proxy;
mod security;

use std::net::SocketAddr;

use anyhow::Result;
use tokio::net::TcpListener;
use tracing::info;

use app::create_app;
use config::Config;
use state::AppState;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let config = Config::load("config/config.toml")?;

    let dns = dns::manager::DnsManager::load("config/dns.toml")?;

    let state = AppState::new(config.clone(), dns);
    let cache = state.cache.clone();

    tokio::spawn(async move {
        let interval = std::time::Duration::from_secs(60);

        loop {
            tokio::time::sleep(interval).await;
            let removed = cache.cleanup();

            tracing::debug!(removed, "cache cleanup");
        }
    });

    let app = create_app(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));

    let listener = TcpListener::bind(addr).await?;

    info!("Listening on http://{}", addr);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
