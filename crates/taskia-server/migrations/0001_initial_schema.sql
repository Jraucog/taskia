PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE COLLATE NOCASE,
    email TEXT NOT NULL DEFAULT '',
    first_name TEXT NOT NULL DEFAULT '',
    last_name TEXT NOT NULL DEFAULT '',
    password_hash TEXT NOT NULL,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE IF NOT EXISTS coach_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    tone TEXT NOT NULL DEFAULT 'drill_sergeant',
    avatar_emoji TEXT NOT NULL DEFAULT '🔥',
    bio TEXT NOT NULL DEFAULT '',
    morning_quote TEXT NOT NULL DEFAULT '¡Despierta! Hoy es el día para mover la aguja.',
    midday_reminder TEXT NOT NULL DEFAULT '¿Ya avanzaste en tu acción prioritaria?',
    evening_warning TEXT NOT NULL DEFAULT 'El día casi termina. No te vayas a dormir debiendo tu hábito.'
);

CREATE TABLE IF NOT EXISTS user_coach_preferences (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    coach_id INTEGER NULL REFERENCES coach_profiles(id) ON DELETE SET NULL,
    notifications_enabled INTEGER NOT NULL DEFAULT 0,
    push_subscription TEXT NOT NULL DEFAULT '{}',
    intensity_level INTEGER NOT NULL DEFAULT 3
);

CREATE TABLE IF NOT EXISTS programs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    category TEXT NOT NULL DEFAULT 'Fitness',
    duration_days INTEGER NOT NULL DEFAULT 30,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE IF NOT EXISTS program_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    program_id INTEGER NOT NULL REFERENCES programs(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    day_offset INTEGER NOT NULL DEFAULT 0,
    habit_type TEXT NOT NULL DEFAULT 'boolean',
    target_value REAL NOT NULL DEFAULT 1.0,
    unit TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    estimated_minutes INTEGER NOT NULL DEFAULT 5
);

CREATE TABLE IF NOT EXISTS program_enrollments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    program_id INTEGER NOT NULL REFERENCES programs(id) ON DELETE CASCADE,
    start_date TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    UNIQUE(user_id, program_id)
);

CREATE TABLE IF NOT EXISTS habits (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    enrollment_id INTEGER NULL REFERENCES program_enrollments(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    habit_type TEXT NOT NULL DEFAULT 'boolean',
    target_value REAL NOT NULL DEFAULT 1.0,
    unit TEXT NOT NULL DEFAULT '',
    estimated_minutes INTEGER NOT NULL DEFAULT 5,
    reminder_time TEXT NULL,
    frequency_type TEXT NOT NULL DEFAULT 'daily',
    days_of_week TEXT NOT NULL DEFAULT '0,1,2,3,4,5,6',
    day_offset INTEGER NULL,
    weekly_target INTEGER NOT NULL DEFAULT 7,
    sla_target_percent INTEGER NOT NULL DEFAULT 80,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS habit_shared_with (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    habit_id INTEGER NOT NULL REFERENCES habits(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(habit_id, user_id)
);

CREATE TABLE IF NOT EXISTS habit_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    habit_id INTEGER NOT NULL REFERENCES habits(id) ON DELETE CASCADE,
    date TEXT NOT NULL,
    value REAL NOT NULL DEFAULT 0.0,
    completed INTEGER NOT NULL DEFAULT 0,
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    UNIQUE(habit_id, date)
);

CREATE INDEX IF NOT EXISTS idx_habits_user_active ON habits(user_id, active);
CREATE INDEX IF NOT EXISTS idx_habit_logs_habit_date ON habit_logs(habit_id, date);
CREATE INDEX IF NOT EXISTS idx_program_items_program ON program_items(program_id, day_offset, id);
CREATE INDEX IF NOT EXISTS idx_habit_shared_user ON habit_shared_with(user_id, habit_id);
