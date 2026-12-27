use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use chrono::Duration;
use sqlx::SqlitePool;
use taskia_shared::dto::{
    AuthResponseDto, LoginRequestDto, RefreshRequestDto, RefreshResponseDto, RegisterRequestDto,
    UpdateMeRequestDto, UserCoachPreferenceDto, UserDto,
};

use crate::AppState;
use crate::auth::extractor::AuthUser;
use crate::auth::jwt::{issue_token, issue_token_pair, verify_token};
use crate::auth::password::{
    VerifyOutcome, hash_password, validate_password_strength, verify_password,
};
use crate::error::AppError;
use crate::routes::coaches::fetch_coach_by_id;

pub(crate) async fn load_user_dto(
    pool: &SqlitePool,
    user_id: i64,
    ensure_pref: bool,
) -> Result<UserDto, AppError> {
    let row: Option<(i64, String, String, String, String)> =
        sqlx::query_as("SELECT id, username, email, first_name, last_name FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;

    let (id, username, email, first_name, last_name) =
        row.ok_or_else(|| AppError::NotFound("Usuario no encontrado".to_owned()))?;

    if ensure_pref {
        sqlx::query("INSERT OR IGNORE INTO user_coach_preferences (user_id) VALUES (?)")
            .bind(id)
            .execute(pool)
            .await?;
    }

    let pref_row: Option<(i64, i64, Option<i64>, i64, i32)> = sqlx::query_as(
        "SELECT id, user_id, coach_id, notifications_enabled, intensity_level \
         FROM user_coach_preferences WHERE user_id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    let coach_preference = if let Some((pref_id, pref_user, coach_id, notif, intensity)) = pref_row
    {
        let coach_details = match coach_id {
            Some(cid) => fetch_coach_by_id(pool, cid).await?,
            None => None,
        };
        Some(UserCoachPreferenceDto {
            id: pref_id,
            user: pref_user,
            coach: coach_id,
            coach_details,
            notifications_enabled: notif != 0,
            intensity_level: intensity,
        })
    } else {
        None
    };

    Ok(UserDto {
        id,
        username,
        email,
        first_name,
        last_name,
        coach_preference,
    })
}

/// `POST /api/auth/register/`
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequestDto>,
) -> Result<(StatusCode, Json<AuthResponseDto>), AppError> {
    let username = payload.username.trim();
    if username.is_empty() || username.len() > 150 {
        return Err(AppError::BadRequest(
            "El nombre de usuario debe tener entre 1 y 150 caracteres.".to_owned(),
        ));
    }

    validate_password_strength(&payload.password)?;

    let exists: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM users WHERE username = ? COLLATE NOCASE LIMIT 1")
            .bind(username)
            .fetch_optional(&state.pool)
            .await?;
    if exists.is_some() {
        return Err(AppError::BadRequest(
            "Ese nombre de usuario ya está registrado.".to_owned(),
        ));
    }

    let raw_password = payload.password.clone();
    let password_hash = tokio::task::spawn_blocking(move || hash_password(&raw_password))
        .await
        .map_err(|e| AppError::Internal(format!("password task failed: {e}")))??;

    let res = sqlx::query("INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)")
        .bind(username)
        .bind(payload.email.trim())
        .bind(&password_hash)
        .execute(&state.pool)
        .await
        .map_err(|err| {
            if err.to_string().contains("UNIQUE") {
                AppError::BadRequest("Ese nombre de usuario ya está registrado.".to_owned())
            } else {
                AppError::Database(err)
            }
        })?;

    let user_id = res.last_insert_rowid();
    let user = load_user_dto(&state.pool, user_id, false).await?;
    let tokens = issue_token_pair(user.id, &user.username, &state.config.jwt_secret)?;

    Ok((StatusCode::CREATED, Json(AuthResponseDto { user, tokens })))
}

/// `POST /api/auth/login/`
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequestDto>,
) -> Result<Json<AuthResponseDto>, AppError> {
    let username = payload.username.trim();
    let row: Option<(i64, String, String, i64)> = sqlx::query_as(
        "SELECT id, username, password_hash, is_active FROM users WHERE username = ? LIMIT 1",
    )
    .bind(username)
    .fetch_optional(&state.pool)
    .await?;

    let Some((user_id, stored_username, stored_hash, is_active)) = row else {
        return Err(AppError::Unauthorized("Credenciales invalidas".to_owned()));
    };

    if is_active == 0 {
        return Err(AppError::Unauthorized("Cuenta inactiva".to_owned()));
    }

    let pw_check = payload.password.clone();
    let hash_for_check = stored_hash.clone();
    let outcome = tokio::task::spawn_blocking(move || verify_password(&pw_check, &hash_for_check))
        .await
        .map_err(|e| AppError::Internal(format!("verify task failed: {e}")))?;

    match outcome {
        VerifyOutcome::Invalid => {
            return Err(AppError::Unauthorized("Credenciales invalidas".to_owned()));
        }
        VerifyOutcome::ValidNeedsRehash => {
            let pw_rehash = payload.password.clone();
            if let Ok(Ok(upgraded)) =
                tokio::task::spawn_blocking(move || hash_password(&pw_rehash)).await
            {
                let _ = sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
                    .bind(&upgraded)
                    .bind(user_id)
                    .execute(&state.pool)
                    .await;
            }
        }
        VerifyOutcome::ValidCurrent => {}
    }

    let user = load_user_dto(&state.pool, user_id, false).await?;
    let tokens = issue_token_pair(user_id, &stored_username, &state.config.jwt_secret)?;
    Ok(Json(AuthResponseDto { user, tokens }))
}

/// `POST /api/auth/refresh/`
pub async fn refresh(
    State(state): State<AppState>,
    Json(payload): Json<RefreshRequestDto>,
) -> Result<Json<RefreshResponseDto>, AppError> {
    let claims = verify_token(&payload.refresh, "refresh", &state.config.jwt_secret)?;
    let active_row: Option<(i64,)> =
        sqlx::query_as("SELECT is_active FROM users WHERE id = ? LIMIT 1")
            .bind(claims.user_id)
            .fetch_optional(&state.pool)
            .await?;
    if !matches!(active_row, Some((1,))) {
        return Err(AppError::Unauthorized(
            "Usuario inactivo o inexistente".to_owned(),
        ));
    }

    let access = issue_token(
        claims.user_id,
        &claims.username,
        "access",
        Duration::days(30),
        &state.config.jwt_secret,
    )?;
    Ok(Json(RefreshResponseDto { access }))
}

/// `GET /api/auth/me/`
pub async fn get_me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<UserDto>, AppError> {
    let user = load_user_dto(&state.pool, auth.id, true).await?;
    Ok(Json(user))
}

/// `POST /api/auth/me/`
pub async fn update_me(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<UpdateMeRequestDto>,
) -> Result<Json<UserDto>, AppError> {
    sqlx::query("INSERT OR IGNORE INTO user_coach_preferences (user_id) VALUES (?)")
        .bind(auth.id)
        .execute(&state.pool)
        .await?;

    if let Some(coach_id) = payload.coach_id {
        let valid_coach = fetch_coach_by_id(&state.pool, coach_id)
            .await?
            .map(|c| c.id);
        sqlx::query("UPDATE user_coach_preferences SET coach_id = ? WHERE user_id = ?")
            .bind(valid_coach)
            .bind(auth.id)
            .execute(&state.pool)
            .await?;
    }

    if let Some(notif) = payload.notifications_enabled {
        sqlx::query(
            "UPDATE user_coach_preferences SET notifications_enabled = ? WHERE user_id = ?",
        )
        .bind(i64::from(notif))
        .bind(auth.id)
        .execute(&state.pool)
        .await?;
    }

    if let Some(intensity) = payload.intensity_level {
        let bounded = intensity.clamp(1, 3);
        sqlx::query("UPDATE user_coach_preferences SET intensity_level = ? WHERE user_id = ?")
            .bind(bounded)
            .bind(auth.id)
            .execute(&state.pool)
            .await?;
    }

    let user = load_user_dto(&state.pool, auth.id, true).await?;
    Ok(Json(user))
}
