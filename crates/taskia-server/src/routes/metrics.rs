use axum::Json;
use axum::extract::State;
use chrono::{Duration, Utc};
use serde_json::{Value, json};
use taskia_shared::dto::MetricsSummaryDto;
use taskia_shared::sla::is_scheduled_on;

use crate::AppState;
use crate::auth::extractor::AuthUser;
use crate::error::AppError;
use crate::routes::auth::load_user_dto;
use crate::routes::habits::{HabitRow, row_schedule_spec};

/// `GET /api/health/`
pub async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({
        "status": "ok",
        "engine": "taskia-rust",
        "version": env!("CARGO_PKG_VERSION")
    })))
}

/// `GET /api/metrics/summary/`
pub async fn summary(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<MetricsSummaryDto>, AppError> {
    let today = Utc::now().date_naive();
    let today_str = today.format("%Y-%m-%d").to_string();
    let seven_days_ago_str = (today - Duration::days(6)).format("%Y-%m-%d").to_string();

    let current_user = load_user_dto(&state.pool, auth.id, true).await?;

    let rows: Vec<HabitRow> = sqlx::query_as(
        "SELECT h.id, h.user_id, u.username AS owner_username, h.enrollment_id, \
                pe.start_date AS enrollment_start_date, h.title, h.description, h.habit_type, \
                h.target_value, h.unit, h.estimated_minutes, h.reminder_time, h.frequency_type, \
                h.days_of_week, h.day_offset, h.weekly_target, h.sla_target_percent, \
                h.active, h.created_at \
         FROM habits h \
         JOIN users u ON u.id = h.user_id \
         LEFT JOIN program_enrollments pe ON pe.id = h.enrollment_id \
         WHERE h.user_id = ? AND h.active = 1",
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    let total_active_habits = rows.len();
    let mut scheduled_today_count = 0usize;
    let mut completed_today = 0usize;
    let mut total_evaluated_habits = 0usize;
    let mut healthy_habits = 0usize;

    for row in &rows {
        let spec = row_schedule_spec(row);
        if is_scheduled_on(&spec, today) {
            scheduled_today_count += 1;
            let done: Option<(i64,)> = sqlx::query_as(
                "SELECT id FROM habit_logs WHERE habit_id = ? AND date = ? AND completed = 1 LIMIT 1",
            )
            .bind(row.id)
            .bind(&today_str)
            .fetch_optional(&state.pool)
            .await?;
            if done.is_some() {
                completed_today += 1;
            }
        }

        let scheduled_in_window = (0..7)
            .filter(|i| is_scheduled_on(&spec, today - Duration::days(*i)))
            .count();
        if scheduled_in_window == 0 {
            continue;
        }

        total_evaluated_habits += 1;
        let (completed_in_window,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM habit_logs \
             WHERE habit_id = ? AND date >= ? AND date <= ? AND completed = 1",
        )
        .bind(row.id)
        .bind(&seven_days_ago_str)
        .bind(&today_str)
        .fetch_one(&state.pool)
        .await?;

        let rate = (completed_in_window as f64 / scheduled_in_window as f64) * 100.0;
        if rate >= f64::from(row.sla_target_percent) {
            healthy_habits += 1;
        }
    }

    let today_compliance_percent = if scheduled_today_count > 0 {
        (((completed_today as f64 / scheduled_today_count as f64) * 100.0) * 10.0).round() / 10.0
    } else {
        100.0
    };

    let habits_meeting_sla_percent = if total_evaluated_habits > 0 {
        (((healthy_habits as f64 / total_evaluated_habits as f64) * 100.0) * 10.0).round() / 10.0
    } else {
        100.0
    };

    let at_risk_habits = total_evaluated_habits.saturating_sub(healthy_habits);

    Ok(Json(MetricsSummaryDto {
        current_user,
        total_active_habits,
        scheduled_today_count,
        completed_today,
        today_compliance_percent,
        habits_meeting_sla_percent,
        healthy_habits,
        at_risk_habits,
    }))
}
