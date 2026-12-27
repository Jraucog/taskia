use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::{NaiveDate, Utc};
use sqlx::SqlitePool;
use taskia_shared::domain::HabitType;
use taskia_shared::dto::{
    ProgramDto, ProgramEnrollRequestDto, ProgramEnrollResponseDto, ProgramInjectRequestDto,
    ProgramItemDto,
};

use crate::AppState;
use crate::auth::extractor::AuthUser;
use crate::error::AppError;

type ProgramRow = (i64, String, String, String, i32, String);
type ProgramItemRow = (i64, String, i32, String, f64, String, String, i32);

async fn load_program_with_items(
    pool: &SqlitePool,
    row: ProgramRow,
) -> Result<ProgramDto, sqlx::Error> {
    let item_rows: Vec<ProgramItemRow> = sqlx::query_as(
        "SELECT id, title, day_offset, habit_type, target_value, unit, description, estimated_minutes \
         FROM program_items WHERE program_id = ? ORDER BY day_offset ASC, id ASC",
    )
    .bind(row.0)
    .fetch_all(pool)
    .await?;

    let items = item_rows
        .into_iter()
        .map(|it| ProgramItemDto {
            id: it.0,
            title: it.1,
            day_offset: it.2,
            habit_type: HabitType::parse(&it.3).unwrap_or(HabitType::Boolean),
            target_value: it.4,
            unit: it.5,
            description: it.6,
            estimated_minutes: it.7,
        })
        .collect();

    Ok(ProgramDto {
        id: row.0,
        title: row.1,
        description: row.2,
        category: row.3,
        duration_days: row.4,
        created_at: row.5,
        items,
    })
}

/// `GET /api/programs/`
pub async fn list_programs(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProgramDto>>, AppError> {
    let rows: Vec<ProgramRow> = sqlx::query_as(
        "SELECT id, title, description, category, duration_days, created_at \
         FROM programs ORDER BY created_at DESC, id DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(load_program_with_items(&state.pool, row).await?);
    }
    Ok(Json(out))
}

/// `GET /api/programs/{id}/`
pub async fn get_program(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<ProgramDto>, AppError> {
    let row: Option<ProgramRow> = sqlx::query_as(
        "SELECT id, title, description, category, duration_days, created_at \
         FROM programs WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;

    let row = row.ok_or_else(|| AppError::NotFound(format!("Programa {id} no encontrado")))?;
    let dto = load_program_with_items(&state.pool, row).await?;
    Ok(Json(dto))
}

/// `POST /api/programs/inject/`
pub async fn inject_program(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(payload): Json<ProgramInjectRequestDto>,
) -> Result<(StatusCode, Json<ProgramDto>), AppError> {
    let title = payload.title.trim();
    if title.is_empty() || title.len() > 200 {
        return Err(AppError::BadRequest(
            "El título del programa debe tener entre 1 y 200 caracteres.".to_owned(),
        ));
    }

    let mut tx = state.pool.begin().await?;
    let res = sqlx::query(
        "INSERT INTO programs (title, description, category, duration_days) VALUES (?, ?, ?, ?)",
    )
    .bind(title)
    .bind(payload.description.trim())
    .bind(payload.category.trim())
    .bind(payload.duration_days.max(1))
    .execute(&mut *tx)
    .await?;
    let program_id = res.last_insert_rowid();

    for item in &payload.items {
        let item_title = item.title.trim();
        if item_title.is_empty() {
            continue;
        }
        sqlx::query(
            "INSERT INTO program_items \
             (program_id, title, day_offset, habit_type, target_value, unit, description, estimated_minutes) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(program_id)
        .bind(item_title)
        .bind(item.day_offset.max(0))
        .bind(item.habit_type.as_str())
        .bind(item.target_value.max(0.1))
        .bind(item.unit.trim())
        .bind(item.description.trim())
        .bind(item.estimated_minutes.clamp(1, 360))
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let row: ProgramRow = sqlx::query_as(
        "SELECT id, title, description, category, duration_days, created_at FROM programs WHERE id = ?",
    )
    .bind(program_id)
    .fetch_one(&state.pool)
    .await?;

    let dto = load_program_with_items(&state.pool, row).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

/// `POST /api/programs/{id}/enroll/`
pub async fn enroll_program(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    payload: Option<Json<ProgramEnrollRequestDto>>,
) -> Result<Json<ProgramEnrollResponseDto>, AppError> {
    let row: Option<ProgramRow> = sqlx::query_as(
        "SELECT id, title, description, category, duration_days, created_at FROM programs WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;

    let row = row.ok_or_else(|| AppError::NotFound(format!("Programa {id} no encontrado")))?;
    let program = load_program_with_items(&state.pool, row).await?;

    let start_date = match payload.and_then(|p| p.0.start_date) {
        Some(raw) => NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
            .map_err(|_| {
                AppError::BadRequest("start_date debe usar formato YYYY-MM-DD".to_owned())
            })?
            .format("%Y-%m-%d")
            .to_string(),
        None => Utc::now().date_naive().format("%Y-%m-%d").to_string(),
    };

    let existing_enrollment: Option<(i64,)> = sqlx::query_as(
        "SELECT id FROM program_enrollments WHERE user_id = ? AND program_id = ? LIMIT 1",
    )
    .bind(auth.id)
    .bind(program.id)
    .fetch_optional(&state.pool)
    .await?;

    let enrollment_id = if let Some((eid,)) = existing_enrollment {
        sqlx::query("UPDATE program_enrollments SET start_date = ?, active = 1 WHERE id = ?")
            .bind(&start_date)
            .bind(eid)
            .execute(&state.pool)
            .await?;
        eid
    } else {
        let res = sqlx::query(
            "INSERT INTO program_enrollments (user_id, program_id, start_date, active) \
             VALUES (?, ?, ?, 1)",
        )
        .bind(auth.id)
        .bind(program.id)
        .bind(&start_date)
        .execute(&state.pool)
        .await?;
        res.last_insert_rowid()
    };

    // Only treat as sequential day-by-day program if it defines multi-day offsets (e.g. Brian Tracy 0..20)
    let is_sequential = program.items.iter().any(|it| it.day_offset > 0);

    let mut created_titles = Vec::new();
    for item in &program.items {
        let habit_title = format!("[{}] {}", program.title, item.title);
        let existing_habit: Option<(i64,)> = sqlx::query_as(
            "SELECT id FROM habits WHERE user_id = ? AND enrollment_id = ? AND title = ? LIMIT 1",
        )
        .bind(auth.id)
        .bind(enrollment_id)
        .bind(&habit_title)
        .fetch_optional(&state.pool)
        .await?;

        if existing_habit.is_none() {
            let offset_val = is_sequential.then_some(item.day_offset);
            sqlx::query(
                "INSERT INTO habits \
                 (user_id, enrollment_id, title, description, habit_type, target_value, unit, \
                  estimated_minutes, frequency_type, days_of_week, day_offset, weekly_target, \
                  sla_target_percent, active) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'daily', '0,1,2,3,4,5,6', ?, 7, 85, 1)",
            )
            .bind(auth.id)
            .bind(enrollment_id)
            .bind(&habit_title)
            .bind(&item.description)
            .bind(item.habit_type.as_str())
            .bind(item.target_value)
            .bind(&item.unit)
            .bind(item.estimated_minutes)
            .bind(offset_val)
            .execute(&state.pool)
            .await?;
            created_titles.push(habit_title);
        }
    }

    Ok(Json(ProgramEnrollResponseDto {
        message: format!("Inscrito exitosamente en '{}'", program.title),
        enrollment_id,
        created_habits_count: created_titles.len(),
        habits: created_titles,
    }))
}
