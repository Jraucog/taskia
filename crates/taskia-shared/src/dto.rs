use serde::{Deserialize, Serialize};

use crate::domain::{CoachTone, FrequencyType, HabitType};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoachProfileDto {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub tone: CoachTone,
    pub tone_display: String,
    pub avatar_emoji: String,
    pub bio: String,
    pub morning_quote: String,
    pub midday_reminder: String,
    pub evening_warning: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserCoachPreferenceDto {
    pub id: i64,
    pub user: i64,
    pub coach: Option<i64>,
    pub coach_details: Option<CoachProfileDto>,
    pub notifications_enabled: bool,
    pub intensity_level: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub coach_preference: Option<UserCoachPreferenceDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenPairDto {
    pub refresh: String,
    pub access: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthResponseDto {
    pub user: UserDto,
    pub tokens: TokenPairDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterRequestDto {
    pub username: String,
    #[serde(default)]
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginRequestDto {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshRequestDto {
    pub refresh: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshResponseDto {
    pub access: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct UpdateMeRequestDto {
    pub coach_id: Option<i64>,
    pub notifications_enabled: Option<bool>,
    pub intensity_level: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgramItemDto {
    #[serde(default)]
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub day_offset: i32,
    #[serde(default)]
    pub habit_type: HabitType,
    #[serde(default = "default_target_value")]
    pub target_value: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_estimated_minutes")]
    pub estimated_minutes: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgramDto {
    #[serde(default)]
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default = "default_duration_days")]
    pub duration_days: i32,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub items: Vec<ProgramItemDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgramInjectRequestDto {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_inject_category")]
    pub category: String,
    #[serde(default = "default_duration_days")]
    pub duration_days: i32,
    #[serde(default)]
    pub items: Vec<ProgramItemDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ProgramEnrollRequestDto {
    pub start_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramEnrollResponseDto {
    pub message: String,
    pub enrollment_id: i64,
    pub created_habits_count: usize,
    pub habits: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HabitLogDto {
    pub id: i64,
    pub habit: i64,
    pub date: String,
    pub value: f64,
    pub completed: bool,
    pub is_in_sla: bool,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayHistoryDto {
    pub date: String,
    pub day_name: String,
    pub completed: bool,
    pub scheduled: bool,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplianceSummaryDto {
    pub completed_last_7_days: usize,
    pub scheduled_last_7_days: usize,
    pub rate_percent: f64,
    pub meets_sla: bool,
    pub history: Vec<DayHistoryDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HabitDto {
    pub id: i64,
    pub user: i64,
    pub owner_username: String,
    pub enrollment: Option<i64>,
    pub title: String,
    pub description: String,
    pub habit_type: HabitType,
    pub target_value: f64,
    pub unit: String,
    pub estimated_minutes: i32,
    #[serde(default)]
    pub reminder_time: Option<String>,
    pub frequency_type: FrequencyType,
    pub days_of_week: String,
    pub day_offset: Option<i32>,
    pub weekly_target: i32,
    pub sla_target_percent: i32,
    pub active: bool,
    pub created_at: String,
    pub today_log: Option<HabitLogDto>,
    pub compliance_summary: ComplianceSummaryDto,
    pub is_scheduled_today: bool,
    pub shared_with_usernames: Vec<String>,
    pub is_shared: bool,
    #[serde(default)]
    pub reset_on_miss: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HabitWriteRequestDto {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub habit_type: HabitType,
    #[serde(default = "default_target_value")]
    pub target_value: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default = "default_estimated_minutes")]
    pub estimated_minutes: i32,
    #[serde(default)]
    pub reminder_time: Option<String>,
    #[serde(default)]
    pub frequency_type: FrequencyType,
    #[serde(default = "default_days_of_week")]
    pub days_of_week: String,
    #[serde(default)]
    pub day_offset: Option<i32>,
    #[serde(default = "default_weekly_target")]
    pub weekly_target: i32,
    #[serde(default = "default_sla_target")]
    pub sla_target_percent: i32,
    #[serde(default = "default_true")]
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HabitPatchRequestDto {
    pub title: Option<String>,
    pub description: Option<String>,
    pub habit_type: Option<HabitType>,
    pub target_value: Option<f64>,
    pub unit: Option<String>,
    pub estimated_minutes: Option<i32>,
    pub reminder_time: Option<Option<String>>,
    pub frequency_type: Option<FrequencyType>,
    pub days_of_week: Option<String>,
    pub day_offset: Option<Option<i32>>,
    pub weekly_target: Option<i32>,
    pub sla_target_percent: Option<i32>,
    pub active: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ToggleTodayRequestDto {
    pub date: Option<String>,
    pub step: Option<f64>,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToggleTodayResponseDto {
    pub habit_id: i64,
    pub habit_title: String,
    pub date: String,
    pub completed: bool,
    pub value: f64,
    pub is_in_sla: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareHabitRequestDto {
    pub username: String,
    #[serde(default = "default_share_action")]
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareHabitResponseDto {
    pub message: String,
    pub shared_with: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharePlanRequestDto {
    pub plan_name: String,
    pub username: String,
    #[serde(default = "default_share_action")]
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharePlanResponseDto {
    pub message: String,
    pub plan_name: String,
    pub target_user: String,
    pub updated_tasks_count: usize,
    pub shared_with: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetricsSummaryDto {
    pub current_user: UserDto,
    pub total_active_habits: usize,
    pub scheduled_today_count: usize,
    pub completed_today: usize,
    pub today_compliance_percent: f64,
    pub habits_meeting_sla_percent: f64,
    pub healthy_habits: usize,
    pub at_risk_habits: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct StreakData {
    pub current: u32,
    pub best: u32,
}

const fn default_target_value() -> f64 {
    1.0
}

const fn default_estimated_minutes() -> i32 {
    5
}

fn default_category() -> String {
    "Fitness".to_owned()
}

fn default_inject_category() -> String {
    "Training".to_owned()
}

const fn default_duration_days() -> i32 {
    30
}

fn default_days_of_week() -> String {
    "0,1,2,3,4,5,6".to_owned()
}

const fn default_weekly_target() -> i32 {
    7
}

const fn default_sla_target() -> i32 {
    80
}

const fn default_true() -> bool {
    true
}

fn default_share_action() -> String {
    "add".to_owned()
}
