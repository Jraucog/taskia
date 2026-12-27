use std::path::PathBuf;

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

impl ServerConfig {
    /// Loads server configuration from environment variables with safe development defaults.
    #[must_use]
    pub fn from_env() -> Self {
        let host = std::env::var("TASKIA_HOST").unwrap_or_else(|_| "0.0.0.0".to_owned());
        let port = std::env::var("TASKIA_PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(8000);
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/taskia.db?mode=rwc".to_owned());
        let jwt_secret = std::env::var("TASKIA_JWT_SECRET")
            .or_else(|_| std::env::var("DJANGO_SECRET_KEY"))
            .unwrap_or_else(|_| {
                tracing::warn!("TASKIA_JWT_SECRET not set; using ephemeral dev secret");
                "taskia-dev-only-secret-change-in-production-64bytes-minimum".to_owned()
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
            jwt_secret: "test-jwt-secret-key-for-taskia-integration-suite-32b".to_owned(),
            static_dir: None,
            anon_rate_limit_per_min: 120,
            auth_rate_limit_per_min: 300,
        }
    }
}
