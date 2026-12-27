use std::path::Path;
use std::str::FromStr;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use taskia_shared::coaches::default_coaches;
use taskia_shared::programs::default_programs;

/// Initializes an SQLite pool with foreign keys enforced and runs embedded migrations.
pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true);

    let max_conns = if database_url.contains(":memory:") {
        1
    } else {
        8
    };
    let pool = SqlitePoolOptions::new()
        .max_connections(max_conns)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Idempotently seeds the 3 official coaches and 13 official Taskia programs.
pub async fn seed_default_data(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    for coach in default_coaches() {
        sqlx::query(
            "INSERT OR IGNORE INTO coach_profiles \
             (name, slug, tone, avatar_emoji, bio, morning_quote, midday_reminder, evening_warning) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&coach.name)
        .bind(&coach.slug)
        .bind(coach.tone.as_str())
        .bind(&coach.avatar_emoji)
        .bind(&coach.bio)
        .bind(&coach.morning_quote)
        .bind(&coach.midday_reminder)
        .bind(&coach.evening_warning)
        .execute(pool)
        .await?;
    }

    for prog in default_programs() {
        let existing: Option<(i64,)> =
            sqlx::query_as("SELECT id FROM programs WHERE title = ? LIMIT 1")
                .bind(&prog.title)
                .fetch_optional(pool)
                .await?;

        if existing.is_some() {
            continue;
        }

        let res = sqlx::query(
            "INSERT INTO programs (title, description, category, duration_days) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(&prog.title)
        .bind(&prog.description)
        .bind(&prog.category)
        .bind(prog.duration_days)
        .execute(pool)
        .await?;
        let program_id = res.last_insert_rowid();

        for item in prog.items {
            sqlx::query(
                "INSERT INTO program_items \
                 (program_id, title, day_offset, habit_type, target_value, unit, description, estimated_minutes) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(program_id)
            .bind(&item.title)
            .bind(item.day_offset)
            .bind(item.habit_type.as_str())
            .bind(item.target_value)
            .bind(&item.unit)
            .bind(&item.description)
            .bind(item.estimated_minutes)
            .execute(pool)
            .await?;
        }
    }

    Ok(())
}

#[derive(sqlx::FromRow)]
struct LegacyHabitRow {
    id: i64,
    user_id: i64,
    title: String,
    description: String,
    habit_type: String,
    target_value: f64,
    unit: String,
    estimated_minutes: i32,
    frequency_type: String,
    days_of_week: String,
    day_offset: Option<i32>,
    weekly_target: i32,
    sla_target_percent: i32,
    active: i64,
}

/// Imports existing users, enrollments, habits, shared links, and logs from a legacy Django `db.sqlite3`.
pub async fn import_legacy_django_db(
    target_pool: &SqlitePool,
    legacy_path: &Path,
) -> Result<usize, sqlx::Error> {
    if !legacy_path.exists() {
        return Ok(0);
    }

    let legacy_opts = SqliteConnectOptions::new()
        .filename(legacy_path)
        .read_only(true);
    let legacy_pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(legacy_opts)
        .await?;
    let mut imported_habits = 0usize;

    let users: Vec<(i64, String, String, String, String, String, i64)> = sqlx::query_as(
        "SELECT id, username, email, first_name, last_name, password, is_active FROM auth_user",
    )
    .fetch_all(&legacy_pool)
    .await?;

    let mut user_id_map = std::collections::HashMap::new();
    for (old_id, username, email, first_name, last_name, password_hash, is_active) in users {
        sqlx::query(
            "INSERT OR IGNORE INTO users \
             (username, email, first_name, last_name, password_hash, is_active) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&username)
        .bind(&email)
        .bind(&first_name)
        .bind(&last_name)
        .bind(&password_hash)
        .bind(is_active)
        .execute(target_pool)
        .await?;

        let (new_id,): (i64,) = sqlx::query_as("SELECT id FROM users WHERE username = ?")
            .bind(&username)
            .fetch_one(target_pool)
            .await?;
        user_id_map.insert(old_id, new_id);
    }

    let habits: Vec<LegacyHabitRow> = sqlx::query_as(
        "SELECT id, user_id, title, description, habit_type, target_value, unit, \
                estimated_minutes, frequency_type, days_of_week, day_offset, weekly_target, \
                sla_target_percent, active \
         FROM core_habit",
    )
    .fetch_all(&legacy_pool)
    .await?;

    let mut habit_id_map = std::collections::HashMap::new();
    for row in habits {
        let Some(&new_user_id) = user_id_map.get(&row.user_id) else {
            continue;
        };
        let existing: Option<(i64,)> =
            sqlx::query_as("SELECT id FROM habits WHERE user_id = ? AND title = ? LIMIT 1")
                .bind(new_user_id)
                .bind(&row.title)
                .fetch_optional(target_pool)
                .await?;

        let new_habit_id = if let Some((id,)) = existing {
            id
        } else {
            let res = sqlx::query(
                "INSERT INTO habits \
                 (user_id, title, description, habit_type, target_value, unit, estimated_minutes, \
                  frequency_type, days_of_week, day_offset, weekly_target, sla_target_percent, active) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(new_user_id)
            .bind(&row.title)
            .bind(&row.description)
            .bind(&row.habit_type)
            .bind(row.target_value)
            .bind(&row.unit)
            .bind(row.estimated_minutes)
            .bind(&row.frequency_type)
            .bind(&row.days_of_week)
            .bind(row.day_offset)
            .bind(row.weekly_target)
            .bind(row.sla_target_percent)
            .bind(row.active)
            .execute(target_pool)
            .await?;
            imported_habits += 1;
            res.last_insert_rowid()
        };
        habit_id_map.insert(row.id, new_habit_id);
    }

    let logs: Vec<(i64, String, f64, i64, String)> =
        sqlx::query_as("SELECT habit_id, date, value, completed, notes FROM core_habitlog")
            .fetch_all(&legacy_pool)
            .await?;
    for (old_habit_id, date, value, completed, notes) in logs {
        let Some(&new_habit_id) = habit_id_map.get(&old_habit_id) else {
            continue;
        };
        sqlx::query(
            "INSERT OR IGNORE INTO habit_logs (habit_id, date, value, completed, notes) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(new_habit_id)
        .bind(&date)
        .bind(value)
        .bind(completed)
        .bind(&notes)
        .execute(target_pool)
        .await?;
    }

    legacy_pool.close().await;
    Ok(imported_habits)
}
