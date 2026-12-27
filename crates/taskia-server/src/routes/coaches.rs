use axum::Json;
use axum::extract::{Path, State};
use sqlx::SqlitePool;
use taskia_shared::domain::CoachTone;
use taskia_shared::dto::CoachProfileDto;

use crate::AppState;
use crate::error::AppError;

type CoachRow = (
    i64,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
);

pub(crate) fn row_to_coach_dto(row: CoachRow) -> CoachProfileDto {
    let tone = CoachTone::parse(&row.3).unwrap_or(CoachTone::DrillSergeant);
    CoachProfileDto {
        id: row.0,
        name: row.1,
        slug: row.2,
        tone,
        tone_display: tone.display_es().to_owned(),
        avatar_emoji: row.4,
        bio: row.5,
        morning_quote: row.6,
        midday_reminder: row.7,
        evening_warning: row.8,
    }
}

pub(crate) async fn fetch_coach_by_id(
    pool: &SqlitePool,
    coach_id: i64,
) -> Result<Option<CoachProfileDto>, sqlx::Error> {
    let row: Option<CoachRow> = sqlx::query_as(
        "SELECT id, name, slug, tone, avatar_emoji, bio, morning_quote, midday_reminder, evening_warning \
         FROM coach_profiles WHERE id = ?",
    )
    .bind(coach_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(row_to_coach_dto))
}

/// `GET /api/coaches/`
pub async fn list_coaches(
    State(state): State<AppState>,
) -> Result<Json<Vec<CoachProfileDto>>, AppError> {
    let rows: Vec<CoachRow> = sqlx::query_as(
        "SELECT id, name, slug, tone, avatar_emoji, bio, morning_quote, midday_reminder, evening_warning \
         FROM coach_profiles ORDER BY id ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows.into_iter().map(row_to_coach_dto).collect()))
}

/// `GET /api/coaches/{id}/`
pub async fn get_coach(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<CoachProfileDto>, AppError> {
    let coach = fetch_coach_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Coach {id} no encontrado")))?;
    Ok(Json(coach))
}
