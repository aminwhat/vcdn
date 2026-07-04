#!/usr/bin/env bash
set -e

echo "🚀 Setting up VCDN shared foundation..."

# Rename crates
mv crates/common crates/vcdn-common
mv crates/config crates/vcdn-config
mv crates/errors crates/vcdn-errors
mv crates/events crates/vcdn-events
mv crates/models crates/vcdn-models
mv crates/telemetry crates/vcdn-telemetry

# Update workspace members
sed -i.bak \
  -e 's|crates/common|crates/vcdn-common|g' \
  -e 's|crates/config|crates/vcdn-config|g' \
  -e 's|crates/errors|crates/vcdn-errors|g' \
  -e 's|crates/events|crates/vcdn-events|g' \
  -e 's|crates/models|crates/vcdn-models|g' \
  -e 's|crates/telemetry|crates/vcdn-telemetry|g' \
  Cargo.toml

rm Cargo.toml.bak

############################################
# vcdn-common
############################################

cat > crates/vcdn-common/src/lib.rs <<'EOF'
pub type Uuid = uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: String,
}
EOF

cat > crates/vcdn-common/Cargo.toml <<'EOF'
[package]
name = "vcdn-common"
version.workspace = true
edition.workspace = true

[dependencies]
serde.workspace = true
uuid.workspace = true
EOF

############################################
# vcdn-config
############################################

cat > crates/vcdn-config/src/lib.rs <<'EOF'
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub app: AppConfig,
    pub server: ServerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub environment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self {
            app: AppConfig {
                name: "vcdn".into(),
                environment: "development".into(),
            },
            server: ServerConfig {
                host: "0.0.0.0".into(),
                port: 8080,
            },
        })
    }
}
EOF

cat > crates/vcdn-config/Cargo.toml <<'EOF'
[package]
name = "vcdn-config"
version.workspace = true
edition.workspace = true

[dependencies]
serde.workspace = true
anyhow.workspace = true
EOF

############################################
# telemetry
############################################

cat > crates/vcdn-telemetry/src/lib.rs <<'EOF'
pub fn init() {
    tracing_subscriber::fmt::init();
}
EOF

cat > crates/vcdn-telemetry/Cargo.toml <<'EOF'
[package]
name = "vcdn-telemetry"
version.workspace = true
edition.workspace = true

[dependencies]
tracing.workspace = true
tracing-subscriber.workspace = true
EOF

############################################
# errors
############################################

cat > crates/vcdn-errors/src/lib.rs <<'EOF'
pub type Result<T> = anyhow::Result<T>;
EOF

cat > crates/vcdn-errors/Cargo.toml <<'EOF'
[package]
name = "vcdn-errors"
version.workspace = true
edition.workspace = true

[dependencies]
anyhow.workspace = true
EOF

############################################
# events
############################################

cat > crates/vcdn-events/src/lib.rs <<'EOF'
#[derive(Debug)]
pub enum Event {}
EOF

cat > crates/vcdn-events/Cargo.toml <<'EOF'
[package]
name = "vcdn-events"
version.workspace = true
edition.workspace = true
EOF

############################################
# models
############################################

cat > crates/vcdn-models/src/lib.rs <<'EOF'
#[derive(Debug, Clone)]
pub struct Placeholder;
EOF

cat > crates/vcdn-models/Cargo.toml <<'EOF'
[package]
name = "vcdn-models"
version.workspace = true
edition.workspace = true
EOF

############################################
# configs
############################################

mkdir -p configs

cat > configs/default.toml <<'EOF'
[app]
name = "vcdn"
environment = "development"

[server]
host = "0.0.0.0"
port = 8080
EOF

cargo fmt

echo ""
echo "✅ Shared foundation created."
echo ""
echo "Next step:"
echo "We'll build the API service with:"
echo " - Axum"
echo " - Health endpoint"
echo " - Config loading"
echo " - Structured logging"