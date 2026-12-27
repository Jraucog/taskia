use axum::Json;
use axum::response::Html;
use serde_json::{Value, json};

/// `GET /api/` — API root discovery matching DRF `DefaultRouter`.
pub async fn api_root() -> Json<Value> {
    Json(json!({
        "programs": "/api/programs/",
        "habits": "/api/habits/",
        "coaches": "/api/coaches/",
        "metrics": "/api/metrics/summary/",
        "health": "/api/health/",
        "schema": "/api/schema/",
        "docs": "/api/docs/"
    }))
}

/// `GET /api/schema/` — `OpenAPI` 3.1.0 specification.
pub async fn openapi_schema() -> Json<Value> {
    Json(json!({
        "openapi": "3.1.0",
        "info": {
            "title": "TASKIA Rust API",
            "version": "2.0.0",
            "description": "High-Performance SLA Habit & Bio-Hacking Operating System — 100% Pure Rust Backend (Axum + SQLx SQLite)."
        },
        "components": {
            "securitySchemes": {
                "bearerAuth": {
                    "type": "http",
                    "scheme": "bearer",
                    "bearerFormat": "JWT"
                }
            }
        },
        "paths": {
            "/api/health/": { "get": { "summary": "Health check" } },
            "/api/auth/register/": { "post": { "summary": "Register user and issue JWT pair" } },
            "/api/auth/login/": { "post": { "summary": "Authenticate user (Argon2id + PBKDF2 legacy upgrade)" } },
            "/api/auth/refresh/": { "post": { "summary": "Refresh JWT access token" } },
            "/api/auth/me/": {
                "get": { "summary": "Current user profile & coach preferences", "security": [{"bearerAuth": []}] },
                "post": { "summary": "Update coach, intensity, and notification preferences", "security": [{"bearerAuth": []}] }
            },
            "/api/coaches/": { "get": { "summary": "List official coaches" } },
            "/api/coaches/{id}/": { "get": { "summary": "Get coach profile by ID" } },
            "/api/programs/": { "get": { "summary": "List training & bio-hacking program catalog" } },
            "/api/programs/{id}/": { "get": { "summary": "Get program details and items" } },
            "/api/programs/inject/": { "post": { "summary": "Inject custom JSON program", "security": [{"bearerAuth": []}] } },
            "/api/programs/{id}/enroll/": { "post": { "summary": "Enroll current user into program", "security": [{"bearerAuth": []}] } },
            "/api/habits/": {
                "get": { "summary": "List active owned & shared habits", "security": [{"bearerAuth": []}] },
                "post": { "summary": "Create habit (with automatic plan collaborator inheritance)", "security": [{"bearerAuth": []}] }
            },
            "/api/habits/today/": { "get": { "summary": "Get today's scheduled habits & run strict sequential auto-reset", "security": [{"bearerAuth": []}] } },
            "/api/habits/{id}/": {
                "get": { "summary": "Retrieve habit", "security": [{"bearerAuth": []}] },
                "put": { "summary": "Replace habit", "security": [{"bearerAuth": []}] },
                "patch": { "summary": "Partially update habit", "security": [{"bearerAuth": []}] },
                "delete": { "summary": "Delete habit", "security": [{"bearerAuth": []}] }
            },
            "/api/habits/{id}/toggle_today/": { "post": { "summary": "Toggle, step, or set value for habit log", "security": [{"bearerAuth": []}] } },
            "/api/habits/{id}/share/": { "post": { "summary": "Add/remove collaborator on single habit (owner-only)", "security": [{"bearerAuth": []}] } },
            "/api/habits/share_plan/": { "post": { "summary": "Add/remove collaborator across all habits of a plan", "security": [{"bearerAuth": []}] } },
            "/api/metrics/summary/": { "get": { "summary": "7-day rolling SLA metrics dashboard summary", "security": [{"bearerAuth": []}] } }
        }
    }))
}

/// `GET /api/docs/` — Interactive Swagger UI served directly from Rust.
pub async fn swagger_ui() -> Html<&'static str> {
    Html(
        r#"<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <title>TASKIA Rust API — Swagger UI</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    window.onload = () => {
      SwaggerUIBundle({ url: '/api/schema/', dom_id: '#swagger-ui' });
    };
  </script>
</body>
</html>"#,
    )
}
