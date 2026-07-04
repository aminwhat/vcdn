mod app;
mod error;
mod health;
mod response;
mod state;

use std::net::SocketAddr;

use tokio::net::TcpListener;
use tracing::info;

use app::create_app;
use state::AppState;
use vcdn_config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    vcdn_telemetry::init();

    let config = Config::load()?;

    let state = AppState::new(config.clone());

    let app = create_app(state);

    let addr =
        SocketAddr::from((config.server.host.parse::<std::net::IpAddr>()?, config.server.port));

    let listener = TcpListener::bind(addr).await?;

    info!(
        host = %config.server.host,
        port = config.server.port,
        "API server started"
    );

    axum::serve(listener, app).await?;

    Ok(())
}
