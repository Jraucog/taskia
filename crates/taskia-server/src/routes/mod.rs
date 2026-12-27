use axum::Router;
use axum::middleware;
use axum::routing::{get, post};
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::AppState;
use crate::middleware::rate_limit::{RateLimiter, rate_limit_middleware};
use crate::middleware::security::security_headers_middleware;

pub mod auth;
pub mod coaches;
pub mod habits;
pub mod metrics;
pub mod openapi;
pub mod programs;

/// Builds the complete Taskia Axum router (API + OpenAPI/Swagger + security/CORS/rate-limit + optional static WASM PWA).
pub fn build_router(state: AppState) -> Router {
    let limiter = RateLimiter::new(
        state.config.anon_rate_limit_per_min,
        state.config.auth_rate_limit_per_min,
        state.config.jwt_secret.clone(),
    );

    let api_router = Router::new()
        .route("/", get(openapi::api_root))
        .route("/health/", get(metrics::health))
        .route("/health", get(metrics::health))
        .route("/schema/", get(openapi::openapi_schema))
        .route("/schema", get(openapi::openapi_schema))
        .route("/docs/", get(openapi::swagger_ui))
        .route("/docs", get(openapi::swagger_ui))
        // Auth
        .route("/auth/register/", post(auth::register))
        .route("/auth/register", post(auth::register))
        .route("/auth/login/", post(auth::login))
        .route("/auth/login", post(auth::login))
        .route("/auth/refresh/", post(auth::refresh))
        .route("/auth/refresh", post(auth::refresh))
        .route("/auth/me/", get(auth::get_me).post(auth::update_me))
        .route("/auth/me", get(auth::get_me).post(auth::update_me))
        // Coaches
        .route("/coaches/", get(coaches::list_coaches))
        .route("/coaches", get(coaches::list_coaches))
        .route("/coaches/{id}/", get(coaches::get_coach))
        .route("/coaches/{id}", get(coaches::get_coach))
        // Programs
        .route("/programs/", get(programs::list_programs))
        .route("/programs", get(programs::list_programs))
        .route("/programs/inject/", post(programs::inject_program))
        .route("/programs/inject", post(programs::inject_program))
        .route("/programs/{id}/", get(programs::get_program))
        .route("/programs/{id}", get(programs::get_program))
        .route("/programs/{id}/enroll/", post(programs::enroll_program))
        .route("/programs/{id}/enroll", post(programs::enroll_program))
        // Habits
        .route("/habits/", get(habits::list_habits).post(habits::create_habit))
        .route("/habits", get(habits::list_habits).post(habits::create_habit))
        .route("/habits/today/", get(habits::today_habits))
        .route("/habits/today", get(habits::today_habits))
        .route("/habits/share_plan/", post(habits::share_plan))
        .route("/habits/share_plan", post(habits::share_plan))
        .route(
            "/habits/{id}/",
            get(habits::get_habit)
                .put(habits::replace_habit)
                .patch(habits::patch_habit)
                .delete(habits::delete_habit),
        )
        .route(
            "/habits/{id}",
            get(habits::get_habit)
                .put(habits::replace_habit)
                .patch(habits::patch_habit)
                .delete(habits::delete_habit),
        )
        .route("/habits/{id}/toggle_today/", post(habits::toggle_today))
        .route("/habits/{id}/toggle_today", post(habits::toggle_today))
        .route("/habits/{id}/share/", post(habits::share_habit))
        .route("/habits/{id}/share", post(habits::share_habit))
        // Metrics
        .route("/metrics/summary/", get(metrics::summary))
        .route("/metrics/summary", get(metrics::summary))
        .layer(middleware::from_fn_with_state(limiter, rate_limit_middleware));

    let static_dir = state.config.static_dir.clone();
    let mut app = Router::new().nest("/api", api_router).with_state(state);

    if let Some(dir) = static_dir {
        let index_file = dir.join("index.html");
        let serve_spa = ServeDir::new(&dir).not_found_service(ServeFile::new(index_file));
        app = app.fallback_service(serve_spa);
    }

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    app.layer(middleware::from_fn(security_headers_middleware))
        .layer(cors)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
}
