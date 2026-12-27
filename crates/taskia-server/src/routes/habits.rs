use std::collections::BTreeSet;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{Duration, NaiveDate, Utc};
use serde::Deserialize;
use sqlx::SqlitePool;
use taskia_shared::domain::{FrequencyType, HabitType};
use taskia_shared::dto::{
    HabitDto, HabitLogDto, HabitPatchRequestDto, HabitWriteRequestDto, ShareHabitRequestDto,
    ShareHabitResponseDto, SharePlanRequestDto, SharePlanResponseDto, ToggleTodayRequestDto,
    ToggleTodayResponseDto,
};
use taskia_shared::sla::{
    LogPoint, ScheduleSpec, calculate_compliance_summary, compute_toggle_outcome,
    extract_plan_name, is_scheduled_on, normalize_search_text, should_reset_sequential_enrollment,
};

use crate::AppState;
use crate::auth::extractor::AuthUser;
use crate::error::AppError;

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct HabitRow {
    pub id: i64,
    pub user_id: i64,
    pub owner_username: String,
    pub enrollment_id: Option<i64>,
    pub enrollment_start_date: Option<String>,
    pub title: String,
    pub description: String,
    pub habit_type: String,
    pub target_value: f64,
    pub unit: String,
    pub estimated_minutes: i32,
    pub reminder_time: Option<String>,
    pub frequency_type: String,
    pub days_of_week: String,
    pub day_offset: Option<i32>,
    pub weekly_target: i32,
    pub sla_target_percent: i32,
    pub active: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct TodayQuery {
    pub all: Option<String>,
}

const SELECT_HABIT_BASE: &str = "\
SELECT h.id, h.user_id, u.username AS owner_username, h.enrollment_id, \
       pe.start_date AS enrollment_start_date, h.title, h.description, h.habit_type, \
       h.target_value, h.unit, h.estimated_minutes, h.reminder_time, h.frequency_type, \
       h.days_of_week, h.day_offset, h.weekly_target, h.sla_target_percent, \
       h.active, h.created_at \
FROM habits h \
JOIN users u ON u.id = h.user_id \
LEFT JOIN program_enrollments pe ON pe.id = h.enrollment_id";

pub(crate) fn row_schedule_spec(row: &HabitRow) -> ScheduleSpec {
    let start_date = row
        .enrollment_start_date
        .as_deref()
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
    ScheduleSpec {
        frequency_type: FrequencyType::parse(&row.frequency_type).unwrap_or(FrequencyType::Daily),
        days_of_week: row.days_of_week.clone(),
        enrollment_start_date: start_date,
        day_offset: row.day_offset,
    }
}

pub(crate) async fn hydrate_habit_dto(
    pool: &SqlitePool,
    row: HabitRow,
    today: NaiveDate,
) -> Result<HabitDto, sqlx::Error> {
    let seven_days_ago = (today - Duration::days(6)).format("%Y-%m-%d").to_string();
    let today_str = today.format("%Y-%m-%d").to_string();

    let log_rows: Vec<(i64, String, f64, i64, String)> = sqlx::query_as(
        "SELECT id, date, value, completed, notes FROM habit_logs \
         WHERE habit_id = ? AND date >= ? AND date <= ?",
    )
    .bind(row.id)
    .bind(&seven_days_ago)
    .bind(&today_str)
    .fetch_all(pool)
    .await?;

    let mut today_log: Option<HabitLogDto> = None;
    let mut points = Vec::with_capacity(log_rows.len());
    for (log_id, date_str, value, completed_int, notes) in log_rows {
        let completed = completed_int != 0;
        if date_str == today_str {
            today_log = Some(HabitLogDto {
                id: log_id,
                habit: row.id,
                date: date_str.clone(),
                value,
                completed,
                is_in_sla: completed,
                notes,
            });
        }
        if let Ok(parsed) = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
            points.push(LogPoint {
                date: parsed,
                value,
                completed,
            });
        }
    }

    let shared_rows: Vec<(String,)> = sqlx::query_as(
        "SELECT u.username FROM habit_shared_with s \
         JOIN users u ON u.id = s.user_id \
         WHERE s.habit_id = ? ORDER BY u.username ASC",
    )
    .bind(row.id)
    .fetch_all(pool)
    .await?;
    let shared_with_usernames: Vec<String> = shared_rows.into_iter().map(|r| r.0).collect();
    let is_shared = !shared_with_usernames.is_empty();

    let spec = row_schedule_spec(&row);
    let compliance_summary =
        calculate_compliance_summary(&spec, &points, row.sla_target_percent, today);
    let is_scheduled_today = is_scheduled_on(&spec, today);

    let title_norm = normalize_search_text(&row.title);
    let reset_on_miss = row.day_offset.is_some()
        || title_norm.contains("brian tracy")
        || title_norm.contains("21 d");

    Ok(HabitDto {
        id: row.id,
        user: row.user_id,
        owner_username: row.owner_username,
        enrollment: row.enrollment_id,
        title: row.title,
        description: row.description,
        habit_type: HabitType::parse(&row.habit_type).unwrap_or(HabitType::Boolean),
        target_value: row.target_value,
        unit: row.unit,
        estimated_minutes: row.estimated_minutes,
        reminder_time: row.reminder_time,
        frequency_type: spec.frequency_type,
        days_of_week: row.days_of_week,
        day_offset: row.day_offset,
        weekly_target: row.weekly_target,
        sla_target_percent: row.sla_target_percent,
        active: row.active != 0,
        created_at: row.created_at,
        today_log,
        compliance_summary,
        is_scheduled_today,
        shared_with_usernames,
        is_shared,
        reset_on_miss,
    })
}

async fn fetch_accessible_habit(
    pool: &SqlitePool,
    habit_id: i64,
    user_id: i64,
) -> Result<Option<HabitRow>, sqlx::Error> {
    let query = format!(
        "{SELECT_HABIT_BASE} \
         WHERE h.id = ? AND h.active = 1 \
           AND (h.user_id = ? OR EXISTS (SELECT 1 FROM habit_shared_with s WHERE s.habit_id = h.id AND s.user_id = ?)) \
         LIMIT 1"
    );
    sqlx::query_as::<_, HabitRow>(&query)
        .bind(habit_id)
        .bind(user_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

async fn fetch_all_accessible_habits(
    pool: &SqlitePool,
    user_id: i64,
) -> Result<Vec<HabitRow>, sqlx::Error> {
    let query = format!(
        "{SELECT_HABIT_BASE} \
         WHERE h.active = 1 \
           AND (h.user_id = ? OR EXISTS (SELECT 1 FROM habit_shared_with s WHERE s.habit_id = h.id AND s.user_id = ?)) \
         ORDER BY h.created_at DESC, h.id DESC"
    );
    sqlx::query_as::<_, HabitRow>(&query)
        .bind(user_id)
        .bind(user_id)
        .fetch_all(pool)
        .await
}

/// Runs strict sequential-program auto-reset for active enrollments of `user_id`.
async fn enforce_sequential_program_resets(
    pool: &SqlitePool,
    user_id: i64,
    today: NaiveDate,
) -> Result<(), sqlx::Error> {
    let enrollments: Vec<(i64, String)> = sqlx::query_as(
        "SELECT id, start_date FROM program_enrollments WHERE user_id = ? AND active = 1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let today_str = today.format("%Y-%m-%d").to_string();

    for (enrollment_id, start_str) in enrollments {
        let Ok(start_date) = NaiveDate::parse_from_str(&start_str, "%Y-%m-%d") else {
            continue;
        };
        if (today - start_date).num_days() <= 0 {
            continue;
        }

        let seq_habits: Vec<(i64, i32)> = sqlx::query_as(
            "SELECT id, day_offset FROM habits \
             WHERE enrollment_id = ? AND active = 1 AND day_offset IS NOT NULL \
             ORDER BY day_offset ASC",
        )
        .bind(enrollment_id)
        .fetch_all(pool)
        .await?;

        if seq_habits.is_empty() {
            continue;
        }

        let mut statuses = Vec::with_capacity(seq_habits.len());
        for (habit_id, offset) in seq_habits {
            let expected_date = start_date + Duration::days(i64::from(offset));
            let expected_str = expected_date.format("%Y-%m-%d").to_string();
            let completed_row: Option<(i64,)> = sqlx::query_as(
                "SELECT id FROM habit_logs WHERE habit_id = ? AND date = ? AND completed = 1 LIMIT 1",
            )
            .bind(habit_id)
            .bind(&expected_str)
            .fetch_optional(pool)
            .await?;
            statuses.push((offset, expected_date, completed_row.is_some()));
        }

        if should_reset_sequential_enrollment(start_date, today, &statuses) {
            sqlx::query("UPDATE program_enrollments SET start_date = ? WHERE id = ?")
                .bind(&today_str)
                .bind(enrollment_id)
                .execute(pool)
                .await?;
        }
    }

    Ok(())
}

/// `GET /api/habits/`
pub async fn list_habits(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<HabitDto>>, AppError> {
    let today = Utc::now().date_naive();
    let rows = fetch_all_accessible_habits(&state.pool, auth.id).await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(hydrate_habit_dto(&state.pool, row, today).await?);
    }
    Ok(Json(out))
}

/// `POST /api/habits/` (with automatic `[PlanName]` collaborator inheritance)
pub async fn create_habit(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<HabitWriteRequestDto>,
) -> Result<(StatusCode, Json<HabitDto>), AppError> {
    let title = payload.title.trim();
    if title.is_empty() || title.len() > 200 {
        return Err(AppError::BadRequest(
            "El título del hábito debe tener entre 1 y 200 caracteres.".to_owned(),
        ));
    }

    let res = sqlx::query(
        "INSERT INTO habits \
         (user_id, title, description, habit_type, target_value, unit, estimated_minutes, \
          reminder_time, frequency_type, days_of_week, day_offset, weekly_target, \
          sla_target_percent, active) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(auth.id)
    .bind(title)
    .bind(payload.description.trim())
    .bind(payload.habit_type.as_str())
    .bind(payload.target_value.max(0.1))
    .bind(payload.unit.trim())
    .bind(payload.estimated_minutes.clamp(1, 360))
    .bind(payload.reminder_time.as_deref())
    .bind(payload.frequency_type.as_str())
    .bind(payload.days_of_week.trim())
    .bind(payload.day_offset)
    .bind(payload.weekly_target.clamp(1, 7))
    .bind(payload.sla_target_percent.clamp(1, 100))
    .bind(i64::from(payload.active))
    .execute(&state.pool)
    .await?;

    let new_habit_id = res.last_insert_rowid();

    // Auto-inherit collaborators from any accessible sibling habit in the same [PlanName]
    if let Some(plan_name) = extract_plan_name(title) {
        let prefix = format!("[{plan_name}]%");
        let sibling: Option<(i64, i64)> = sqlx::query_as(
            "SELECT h.id, h.user_id FROM habits h \
             LEFT JOIN program_enrollments pe ON pe.id = h.enrollment_id \
             LEFT JOIN programs p ON p.id = pe.program_id \
             WHERE h.id != ? AND h.active = 1 \
               AND (h.user_id = ? OR EXISTS (SELECT 1 FROM habit_shared_with s WHERE s.habit_id = h.id AND s.user_id = ?)) \
               AND (h.title LIKE ? OR p.title = ?) \
             LIMIT 1",
        )
        .bind(new_habit_id)
        .bind(auth.id)
        .bind(auth.id)
        .bind(&prefix)
        .bind(plan_name)
        .fetch_optional(&state.pool)
        .await?;

        if let Some((sibling_id, sibling_owner_id)) = sibling {
            let sibling_collabs: Vec<(i64,)> =
                sqlx::query_as("SELECT user_id FROM habit_shared_with WHERE habit_id = ?")
                    .bind(sibling_id)
                    .fetch_all(&state.pool)
                    .await?;

            let mut to_share = BTreeSet::new();
            for (uid,) in sibling_collabs {
                if uid != auth.id {
                    to_share.insert(uid);
                }
            }
            if sibling_owner_id != auth.id {
                to_share.insert(sibling_owner_id);
            }

            for uid in to_share {
                sqlx::query(
                    "INSERT OR IGNORE INTO habit_shared_with (habit_id, user_id) VALUES (?, ?)",
                )
                .bind(new_habit_id)
                .bind(uid)
                .execute(&state.pool)
                .await?;
            }
        }
    }

    let today = Utc::now().date_naive();
    let row = fetch_accessible_habit(&state.pool, new_habit_id, auth.id)
        .await?
        .ok_or_else(|| AppError::Internal("newly created habit missing".to_owned()))?;
    let dto = hydrate_habit_dto(&state.pool, row, today).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

/// `GET /api/habits/{id}/`
pub async fn get_habit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<HabitDto>, AppError> {
    let row = fetch_accessible_habit(&state.pool, id, auth.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Hábito {id} no encontrado")))?;
    let dto = hydrate_habit_dto(&state.pool, row, Utc::now().date_naive()).await?;
    Ok(Json(dto))
}

/// `PUT /api/habits/{id}/`
pub async fn replace_habit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<HabitWriteRequestDto>,
) -> Result<Json<HabitDto>, AppError> {
    let existing = fetch_accessible_habit(&state.pool, id, auth.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Hábito {id} no encontrado")))?;
    if existing.user_id != auth.id {
        return Err(AppError::Forbidden(
            "Solo el creador puede editar este hábito".to_owned(),
        ));
    }

    let title = payload.title.trim();
    if title.is_empty() || title.len() > 200 {
        return Err(AppError::BadRequest(
            "El título del hábito debe tener entre 1 y 200 caracteres.".to_owned(),
        ));
    }

    sqlx::query(
        "UPDATE habits SET title = ?, description = ?, habit_type = ?, target_value = ?, unit = ?, \
         estimated_minutes = ?, reminder_time = ?, frequency_type = ?, days_of_week = ?, \
         day_offset = ?, weekly_target = ?, sla_target_percent = ?, active = ? \
         WHERE id = ?",
    )
    .bind(title)
    .bind(payload.description.trim())
    .bind(payload.habit_type.as_str())
    .bind(payload.target_value.max(0.1))
    .bind(payload.unit.trim())
    .bind(payload.estimated_minutes.clamp(1, 360))
    .bind(payload.reminder_time.as_deref())
    .bind(payload.frequency_type.as_str())
    .bind(payload.days_of_week.trim())
    .bind(payload.day_offset)
    .bind(payload.weekly_target.clamp(1, 7))
    .bind(payload.sla_target_percent.clamp(1, 100))
    .bind(i64::from(payload.active))
    .bind(existing.id)
    .execute(&state.pool)
    .await?;

    let updated = sqlx::query_as::<_, HabitRow>(&format!("{SELECT_HABIT_BASE} WHERE h.id = ?"))
        .bind(existing.id)
        .fetch_one(&state.pool)
        .await?;
    let dto = hydrate_habit_dto(&state.pool, updated, Utc::now().date_naive()).await?;
    Ok(Json(dto))
}

/// `PATCH /api/habits/{id}/`
pub async fn patch_habit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<HabitPatchRequestDto>,
) -> Result<Json<HabitDto>, AppError> {
    let existing = fetch_accessible_habit(&state.pool, id, auth.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Hábito {id} no encontrado")))?;
    if existing.user_id != auth.id {
        return Err(AppError::Forbidden(
            "Solo el creador puede editar este hábito".to_owned(),
        ));
    }

    let title = payload
        .title
        .map(|t| t.trim().to_owned())
        .unwrap_or(existing.title);
    if title.is_empty() || title.len() > 200 {
        return Err(AppError::BadRequest(
            "El título del hábito debe tener entre 1 y 200 caracteres.".to_owned(),
        ));
    }

    let description = payload
        .description
        .map(|d| d.trim().to_owned())
        .unwrap_or(existing.description);
    let habit_type = payload
        .habit_type
        .map_or(existing.habit_type, |t| t.as_str().to_owned());
    let target_value = payload
        .target_value
        .unwrap_or(existing.target_value)
        .max(0.1);
    let unit = payload
        .unit
        .map(|u| u.trim().to_owned())
        .unwrap_or(existing.unit);
    let estimated_minutes = payload
        .estimated_minutes
        .unwrap_or(existing.estimated_minutes)
        .clamp(1, 360);
    let reminder_time = payload.reminder_time.unwrap_or(existing.reminder_time);
    let frequency_type = payload
        .frequency_type
        .map_or(existing.frequency_type, |f| f.as_str().to_owned());
    let days_of_week = payload
        .days_of_week
        .map(|d| d.trim().to_owned())
        .unwrap_or(existing.days_of_week);
    let day_offset = payload.day_offset.unwrap_or(existing.day_offset);
    let weekly_target = payload
        .weekly_target
        .unwrap_or(existing.weekly_target)
        .clamp(1, 7);
    let sla_target_percent = payload
        .sla_target_percent
        .unwrap_or(existing.sla_target_percent)
        .clamp(1, 100);
    let active = payload.active.map_or(existing.active, i64::from);

    sqlx::query(
        "UPDATE habits SET title = ?, description = ?, habit_type = ?, target_value = ?, unit = ?, \
         estimated_minutes = ?, reminder_time = ?, frequency_type = ?, days_of_week = ?, \
         day_offset = ?, weekly_target = ?, sla_target_percent = ?, active = ? \
         WHERE id = ?",
    )
    .bind(&title)
    .bind(&description)
    .bind(&habit_type)
    .bind(target_value)
    .bind(&unit)
    .bind(estimated_minutes)
    .bind(reminder_time.as_deref())
    .bind(&frequency_type)
    .bind(&days_of_week)
    .bind(day_offset)
    .bind(weekly_target)
    .bind(sla_target_percent)
    .bind(active)
    .bind(existing.id)
    .execute(&state.pool)
    .await?;

    let updated = sqlx::query_as::<_, HabitRow>(&format!("{SELECT_HABIT_BASE} WHERE h.id = ?"))
        .bind(existing.id)
        .fetch_one(&state.pool)
        .await?;
    let dto = hydrate_habit_dto(&state.pool, updated, Utc::now().date_naive()).await?;
    Ok(Json(dto))
}

/// `DELETE /api/habits/{id}/`
pub async fn delete_habit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let existing = fetch_accessible_habit(&state.pool, id, auth.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Hábito {id} no encontrado")))?;
    if existing.user_id != auth.id {
        return Err(AppError::Forbidden(
            "Solo el creador puede eliminar este hábito".to_owned(),
        ));
    }

    sqlx::query("DELETE FROM habits WHERE id = ?")
        .bind(existing.id)
        .execute(&state.pool)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/habits/today/`
pub async fn today_habits(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<TodayQuery>,
) -> Result<Json<Vec<HabitDto>>, AppError> {
    let today = Utc::now().date_naive();
    enforce_sequential_program_resets(&state.pool, auth.id, today).await?;

    let show_all = query
        .all
        .as_deref()
        .is_some_and(|v| v.eq_ignore_ascii_case("true"));

    let rows = fetch_all_accessible_habits(&state.pool, auth.id).await?;
    let mut out = Vec::new();
    for row in rows {
        let dto = hydrate_habit_dto(&state.pool, row, today).await?;
        let completed_today = dto.today_log.as_ref().is_some_and(|l| l.completed);
        if show_all || dto.is_scheduled_today || completed_today {
            out.push(dto);
        }
    }
    Ok(Json(out))
}

/// `POST /api/habits/{id}/toggle_today/`
pub async fn toggle_today(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    payload: Option<Json<ToggleTodayRequestDto>>,
) -> Result<Json<ToggleTodayResponseDto>, AppError> {
    let habit = fetch_accessible_habit(&state.pool, id, auth.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Hábito {id} no encontrado")))?;

    let req = payload.map_or_default(|p| p.0);
    let target_date = match req.date {
        Some(raw) => NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
            .map_err(|_| AppError::BadRequest("date debe usar formato YYYY-MM-DD".to_owned()))?
            .format("%Y-%m-%d")
            .to_string(),
        None => Utc::now().date_naive().format("%Y-%m-%d").to_string(),
    };

    let existing_log: Option<(i64, f64, i64)> = sqlx::query_as(
        "SELECT id, value, completed FROM habit_logs WHERE habit_id = ? AND date = ? LIMIT 1",
    )
    .bind(habit.id)
    .bind(&target_date)
    .fetch_optional(&state.pool)
    .await?;

    let (curr_val, curr_completed) =
        existing_log.map_or((0.0, false), |(_, val, comp)| (val, comp != 0));
    let habit_type = HabitType::parse(&habit.habit_type).unwrap_or(HabitType::Boolean);
    let outcome = compute_toggle_outcome(
        habit_type,
        habit.target_value,
        curr_val,
        curr_completed,
        req.step,
        req.value,
    );

    if let Some((log_id, _, _)) = existing_log {
        sqlx::query("UPDATE habit_logs SET value = ?, completed = ? WHERE id = ?")
            .bind(outcome.value)
            .bind(i64::from(outcome.completed))
            .bind(log_id)
            .execute(&state.pool)
            .await?;
    } else {
        sqlx::query(
            "INSERT INTO habit_logs (habit_id, date, value, completed, notes) VALUES (?, ?, ?, ?, '')",
        )
        .bind(habit.id)
        .bind(&target_date)
        .bind(outcome.value)
        .bind(i64::from(outcome.completed))
        .execute(&state.pool)
        .await?;
    }

    Ok(Json(ToggleTodayResponseDto {
        habit_id: habit.id,
        habit_title: habit.title,
        date: target_date,
        completed: outcome.completed,
        value: outcome.value,
        is_in_sla: outcome.completed,
    }))
}

async fn find_user_by_identifier(
    pool: &SqlitePool,
    identifier: &str,
) -> Result<Option<(i64, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, username FROM users \
         WHERE username = ? COLLATE NOCASE OR (email != '' AND email = ? COLLATE NOCASE) \
         LIMIT 1",
    )
    .bind(identifier)
    .bind(identifier)
    .fetch_optional(pool)
    .await
}

/// `POST /api/habits/{id}/share/`
pub async fn share_habit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<ShareHabitRequestDto>,
) -> Result<Json<ShareHabitResponseDto>, AppError> {
    let habit = fetch_accessible_habit(&state.pool, id, auth.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Hábito {id} no encontrado")))?;

    if habit.user_id != auth.id {
        return Err(AppError::Forbidden(
            "Solo el creador puede compartir este hábito".to_owned(),
        ));
    }

    let identifier = payload.username.trim();
    if identifier.is_empty() {
        return Err(AppError::BadRequest(
            "Debes especificar un usuario o email.".to_owned(),
        ));
    }

    let (target_id, target_username) = find_user_by_identifier(&state.pool, identifier)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Usuario '{identifier}' no encontrado")))?;

    if target_id == auth.id {
        return Err(AppError::BadRequest(
            "Ya eres el creador de este hábito".to_owned(),
        ));
    }

    let message = if payload.action.eq_ignore_ascii_case("remove") {
        sqlx::query("DELETE FROM habit_shared_with WHERE habit_id = ? AND user_id = ?")
            .bind(habit.id)
            .bind(target_id)
            .execute(&state.pool)
            .await?;
        format!("Se dejó de compartir con {target_username}")
    } else {
        sqlx::query("INSERT OR IGNORE INTO habit_shared_with (habit_id, user_id) VALUES (?, ?)")
            .bind(habit.id)
            .bind(target_id)
            .execute(&state.pool)
            .await?;
        format!("Hábito compartido exitosamente con {target_username}")
    };

    let shared_rows: Vec<(String,)> = sqlx::query_as(
        "SELECT u.username FROM habit_shared_with s \
         JOIN users u ON u.id = s.user_id \
         WHERE s.habit_id = ? ORDER BY u.username ASC",
    )
    .bind(habit.id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(ShareHabitResponseDto {
        message,
        shared_with: shared_rows.into_iter().map(|r| r.0).collect(),
    }))
}

/// `POST /api/habits/share_plan/`
pub async fn share_plan(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<SharePlanRequestDto>,
) -> Result<Json<SharePlanResponseDto>, AppError> {
    let plan_name = payload.plan_name.trim();
    let identifier = payload.username.trim();
    if plan_name.is_empty() || identifier.is_empty() {
        return Err(AppError::BadRequest(
            "Debes indicar plan_name y username.".to_owned(),
        ));
    }

    let (target_id, target_username) = find_user_by_identifier(&state.pool, identifier)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Usuario '{identifier}' no encontrado")))?;

    if target_id == auth.id {
        return Err(AppError::BadRequest(
            "No puedes compartir un plan contigo mismo.".to_owned(),
        ));
    }

    let prefix = format!("[{plan_name}]%");
    let matching_habits: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT DISTINCT h.id, h.user_id FROM habits h \
         LEFT JOIN program_enrollments pe ON pe.id = h.enrollment_id \
         LEFT JOIN programs p ON p.id = pe.program_id \
         WHERE h.active = 1 \
           AND (h.user_id = ? OR EXISTS (SELECT 1 FROM habit_shared_with s WHERE s.habit_id = h.id AND s.user_id = ?)) \
           AND (h.title LIKE ? OR p.title = ?)",
    )
    .bind(auth.id)
    .bind(auth.id)
    .bind(&prefix)
    .bind(plan_name)
    .fetch_all(&state.pool)
    .await?;

    if matching_habits.is_empty() {
        return Err(AppError::NotFound(format!(
            "No se encontraron tareas activas para el plan '{plan_name}'"
        )));
    }

    let is_remove = payload.action.eq_ignore_ascii_case("remove");
    for &(habit_id, owner_id) in &matching_habits {
        if is_remove {
            sqlx::query("DELETE FROM habit_shared_with WHERE habit_id = ? AND user_id = ?")
                .bind(habit_id)
                .bind(target_id)
                .execute(&state.pool)
                .await?;
        } else if owner_id != target_id {
            sqlx::query(
                "INSERT OR IGNORE INTO habit_shared_with (habit_id, user_id) VALUES (?, ?)",
            )
            .bind(habit_id)
            .bind(target_id)
            .execute(&state.pool)
            .await?;
        }
    }

    let mut all_shared = BTreeSet::new();
    for &(habit_id, _) in &matching_habits {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT u.username FROM habit_shared_with s \
             JOIN users u ON u.id = s.user_id WHERE s.habit_id = ?",
        )
        .bind(habit_id)
        .fetch_all(&state.pool)
        .await?;
        for (uname,) in rows {
            all_shared.insert(uname);
        }
    }

    let verb = if is_remove {
        "dejó de compartir"
    } else {
        "se compartió"
    };
    let count = matching_habits.len();
    Ok(Json(SharePlanResponseDto {
        message: format!("El plan '{plan_name}' ({count} tareas) {verb} con {target_username}"),
        plan_name: plan_name.to_owned(),
        target_user: target_username,
        updated_tasks_count: count,
        shared_with: all_shared.into_iter().collect(),
    }))
}
