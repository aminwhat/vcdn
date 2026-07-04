cat > Cargo.toml <<'EOF'
[workspace]
resolver = "3"

members = [
    "apps/api",
    "apps/dns",
    "apps/edge",
    "apps/analytics",

    "crates/common",
    "crates/config",
    "crates/errors",
    "crates/events",
    "crates/models",
    "crates/telemetry",
]

[workspace.package]
edition = "2024"
version = "0.1.0"
license = "MIT"

[workspace.dependencies]
# Async
tokio = { version = "1", features = ["full"] }

# HTTP
axum = "0.8"
hyper = { version = "1", features = ["full"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Errors
anyhow = "1"
thiserror = "2"

# Logging
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# IDs & Time
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }

# Config
figment = { version = "0.10", features = ["env", "toml"] }

# Async Traits
async-trait = "0.1"

# Utilities
once_cell = "1"

[profile.dev]
opt-level = 0

[profile.release]
lto = "fat"
codegen-units = 1
strip = true
panic = "abort"
EOF

mkdir -p apps crates docs docker scripts configs .github/workflows

for app in api dns edge analytics; do
    cargo new "apps/$app" --bin --vcs none
done

for lib in common config errors events models telemetry; do
    cargo new "crates/$lib" --lib --vcs none
done

cat > rustfmt.toml <<'EOF'
edition = "2024"
newline_style = "Unix"
use_small_heuristics = "Max"
imports_granularity = "Module"
group_imports = "StdExternalCrate"
EOF

cat > .gitignore <<'EOF'
target/
Cargo.lock
.env
.env.*
.idea/
.vscode/
.DS_Store
EOF

cat > README.md <<'EOF'
# VCDN

A Cloudflare-like self-hosted platform written in Rust.
EOF

echo "✅ Workspace created successfully."
echo ""
cargo build