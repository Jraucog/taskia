use std::path::PathBuf;

use anyhow::Context;
use taskia_server::{
    AppState, ServerConfig, build_router, import_legacy_django_db, init_db, seed_default_data,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "taskia_server=info,tower_http=info".into()),
        )
        .init();

    let args: Vec<String> = std::env::args().collect();
    let config = ServerConfig::from_env();

    if let Some(parent) = config
        .database_url
        .strip_prefix("sqlite://")
        .and_then(|rest| rest.split('?').next())
        .map(PathBuf::from)
        .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(&parent)
            .with_context(|| format!("failed to create db directory {}", parent.display()))?;
    }

    let pool = init_db(&config.database_url)
        .await
        .context("failed to initialize SQLite database")?;
    seed_default_data(&pool)
        .await
        .context("failed to seed default Taskia coaches and programs")?;

    if let Some(pos) = args.iter().position(|a| a == "--import-legacy")
        && let Some(path_str) = args.get(pos + 1)
    {
        let imported = import_legacy_django_db(&pool, &PathBuf::from(path_str))
            .await
            .with_context(|| format!("failed to import legacy Django db from {path_str}"))?;
        tracing::info!(
            imported_habits = imported,
            "legacy Django SQLite import complete"
        );
        if args.iter().any(|a| a == "--exit-after-import") {
            return Ok(());
        }
    }

    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to bind listener on {addr}"))?;
    tracing::info!(
        static_dir = ?config.static_dir,
        "TASKIA Pure-Rust server listening on http://{addr}"
    );

    let app = build_router(AppState { pool, config });
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server exited unexpectedly")?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received, stopping TASKIA server gracefully");
}
