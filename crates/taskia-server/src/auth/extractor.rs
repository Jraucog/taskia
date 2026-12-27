use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;

use crate::AppState;
use crate::auth::jwt::verify_token;
use crate::error::AppError;

/// Authenticated user extracted from `Authorization: Bearer <access_token>`.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: i64,
    pub username: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        let res = (|| {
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
            Ok(Self {
                id: claims.user_id,
                username: claims.username,
            })
        })();
        std::future::ready(res)
    }
}
