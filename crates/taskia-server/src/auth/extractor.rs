use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;

use crate::AppState;
use crate::auth::jwt::verify_token;
use crate::error::AppError;

/// Authenticated active user extracted from `Authorization: Bearer <access_token>`.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: i64,
    pub username: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Autenticación requerida".to_owned()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .or_else(|| auth_header.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                AppError::Unauthorized("Encabezado Authorization inválido".to_owned())
            })?;

        let claims = verify_token(token, "access", &state.config.jwt_secret)?;

        let active_row: Option<(i64,)> =
            sqlx::query_as("SELECT is_active FROM users WHERE id = ? LIMIT 1")
                .bind(claims.user_id)
                .fetch_optional(&state.pool)
                .await?;

        if !matches!(active_row, Some((1,))) {
            return Err(AppError::Unauthorized(
                "Cuenta inactiva o inexistente".to_owned(),
            ));
        }

        Ok(Self {
            id: claims.user_id,
            username: claims.username,
        })
    }
}
