use std::path::PathBuf;

use rand_core::{OsRng, RngCore};

/// Server runtime configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub static_dir: Option<PathBuf>,
    pub anon_rate_limit_per_min: u32,
    pub auth_rate_limit_per_min: u32,
}

fn generate_ephemeral_secret() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let mut hex = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

impl ServerConfig {
    /// Loads server configuration from environment variables, generating a CSPRNG ephemeral secret if unset.
    #[must_use]
    pub fn from_env() -> Self {
        let host = std::env::var("TASKIA_HOST").unwrap_or_else(|_| "0.0.0.0".to_owned());
        let port = std::env::var("TASKIA_PORT")
            .or_else(|_| std::env::var("PORT"))
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(8000);
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/taskia.db?mode=rwc".to_owned());
        let jwt_secret = std::env::var("TASKIA_JWT_SECRET")
            .or_else(|_| std::env::var("JWT_SECRET"))
            .or_else(|_| std::env::var("DJANGO_SECRET_KEY"))
            .ok()
            .filter(|s| s.len() >= 32)
            .unwrap_or_else(|| {
                tracing::warn!(
                    "TASKIA_JWT_SECRET not set (or <32 chars); generated random ephemeral CSPRNG secret for this process"
                );
                generate_ephemeral_secret()
            });
        let static_dir = std::env::var("TASKIA_STATIC_DIR")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                let default_dist = PathBuf::from("crates/taskia-web/dist");
                default_dist.exists().then_some(default_dist)
            });

        Self {
            host,
            port,
            database_url,
            jwt_secret,
            static_dir,
            anon_rate_limit_per_min: 120,
            auth_rate_limit_per_min: 300,
        }
    }

    /// Creates an isolated in-memory configuration for integration tests.
    #[must_use]
    pub fn for_testing() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 0,
            database_url: "sqlite::memory:".to_owned(),
            jwt_secret: generate_ephemeral_secret(),
            static_dir: None,
            anon_rate_limit_per_min: 120,
            auth_rate_limit_per_min: 300,
        }
    }
}
