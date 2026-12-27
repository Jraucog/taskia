use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use taskia_shared::dto::TokenPairDto;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: i64,
    pub username: String,
    pub token_type: String,
    pub iat: usize,
    pub exp: usize,
}

/// Issues a JWT access (30d) and refresh (90d) token pair matching `SimpleJWT` parity.
pub fn issue_token_pair(
    user_id: i64,
    username: &str,
    secret: &str,
) -> Result<TokenPairDto, AppError> {
    let access = issue_token(user_id, username, "access", Duration::days(30), secret)?;
    let refresh = issue_token(user_id, username, "refresh", Duration::days(90), secret)?;
    Ok(TokenPairDto { refresh, access })
}

/// Issues a single signed HS256 JWT token.
pub fn issue_token(
    user_id: i64,
    username: &str,
    token_type: &str,
    lifetime: Duration,
    secret: &str,
) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + lifetime;
    let claims = Claims {
        user_id,
        username: username.to_owned(),
        token_type: token_type.to_owned(),
        iat: usize::try_from(now.timestamp()).unwrap_or(0),
        exp: usize::try_from(exp.timestamp()).unwrap_or(0),
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("jwt encode failed: {e}")))
}

/// Decodes and validates a JWT token, enforcing expected `token_type` (`access` or `refresh`).
pub fn verify_token(token: &str, expected_type: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::Unauthorized("Token inválido o expirado".to_owned()))?;

    if data.claims.token_type != expected_type {
        return Err(AppError::Unauthorized("Tipo de token inválido".to_owned()));
    }

    Ok(data.claims)
}
