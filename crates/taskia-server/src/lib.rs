#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use sqlx::SqlitePool;

pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod middleware;
pub mod routes;

pub use crate::config::ServerConfig;
pub use crate::db::{import_legacy_django_db, init_db, seed_default_data};
pub use crate::routes::build_router;

/// Shared application state injected into Axum handlers.
#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: ServerConfig,
}
