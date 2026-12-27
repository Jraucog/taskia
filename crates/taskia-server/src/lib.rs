use axum::Router;
use sqlx::SqlitePool;

pub mod config;
pub mod error;

use crate::config::ServerConfig;

#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: ServerConfig,
}

/// Initializes an SQLite pool and runs embedded schema migrations.
pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePool::connect(database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Seeds official coaches and programs (stubbed for RED TDD phase).
pub async fn seed_default_data(_pool: &SqlitePool) -> Result<(), sqlx::Error> {
    Ok(())
}

/// Builds the full Taskia HTTP router (stubbed for RED TDD phase).
pub fn build_router(_state: AppState) -> Router {
    Router::new()
}
