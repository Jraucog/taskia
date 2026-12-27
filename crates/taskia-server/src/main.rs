use anyhow::Context;
use taskia_server::config::ServerConfig;
use taskia_server::{AppState, build_router, init_db, seed_default_data};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "taskia_server=info,tower_http=info".into()),
        )
        .init();

    let config = ServerConfig::from_env();
    let pool = init_db(&config.database_url)
        .await
        .context("failed to initialize SQLite database")?;
    seed_default_data(&pool)
        .await
        .context("failed to seed default Taskia data")?;

    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to bind listener on {addr}"))?;
    tracing::info!("TASKIA Rust server listening on http://{addr}");

    let app = build_router(AppState { pool, config });
    axum::serve(listener, app)
        .await
        .context("server exited unexpectedly")?;
    Ok(())
}
