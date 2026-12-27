use std::collections::BTreeMap;

use chrono::Utc;
use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use taskia_shared::anxiety::{AssessmentResult, DailyAnxietyLog, ZenSessionRecord};
use taskia_shared::badges::{Badge, default_badges, evaluate_badges};
use taskia_shared::coaches::default_coaches;
use taskia_shared::domain::{FrequencyType, HabitType, ThemeId};
use taskia_shared::dto::{
    CoachProfileDto, ComplianceSummaryDto, HabitDto, MetricsSummaryDto, ProgramDto, StreakData,
    ToggleTodayRequestDto, UserDto,
};
use taskia_shared::programs::default_programs;
use taskia_shared::sla::{apply_local_series_step, apply_local_toggle, update_streak_if_qualified};
use taskia_shared::vision::{
    BrianTracyGoal, VisionCard, default_brian_tracy_goals, default_vision_cards,
};

use crate::{api, audio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Today,
    Anxiety,
    Calendar,
    Vision,
    Programs,
    Inject,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActiveModal {
    None,
    HabitForm(Option<HabitDto>, Option<String>),
    HabitDetail(HabitDto),
    BrianTracyConfirm(HabitDto),
    Breathing(Option<HabitDto>),
    Anki(Option<HabitDto>),
    SkillTree,
    FocusSession,
    UserProfile,
    GrillMe,
    VisionEdit(VisionCard),
    GoalsReference,
    ShareHabit(HabitDto),
    SharePlan(String, Vec<String>),
    ShareSnapshot,
    ProgramPreview(ProgramDto),
    AnxietyAssessment,
    AnxietyCheckIn,
    GroundingSos,
    ZenBubblePop,
    ColorHarmony,
    ZenPathTracing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingAction {
    pub action_type: String,
    pub habit_id: Option<i64>,
    pub step: Option<f64>,
    pub date: String,
}

#[derive(Clone, Copy)]
pub struct AppStore {
    pub auth_token: RwSignal<Option<String>>,
    pub current_user: RwSignal<Option<UserDto>>,
    pub active_tab: RwSignal<ActiveTab>,
    pub active_modal: RwSignal<ActiveModal>,
    pub theme: RwSignal<ThemeId>,
    pub is_online: RwSignal<bool>,
    pub is_syncing: RwSignal<bool>,
    pub toast_message: RwSignal<Option<String>>,
    pub island_expanded: RwSignal<bool>,
    pub habits: RwSignal<Vec<HabitDto>>,
    pub programs: RwSignal<Vec<ProgramDto>>,
    pub coaches: RwSignal<Vec<CoachProfileDto>>,
    pub metrics: RwSignal<Option<MetricsSummaryDto>>,
    pub streak: RwSignal<StreakData>,
    pub badges: RwSignal<Vec<Badge>>,
    pub vision_cards: RwSignal<Vec<VisionCard>>,
    pub goals: RwSignal<Vec<BrianTracyGoal>>,
    pub anxiety_assessments: RwSignal<Vec<AssessmentResult>>,
    pub anxiety_logs: RwSignal<Vec<DailyAnxietyLog>>,
    pub zen_sessions: RwSignal<Vec<ZenSessionRecord>>,
    pub pending_queue: RwSignal<Vec<PendingAction>>,
    pub rest_timer_secs: RwSignal<Option<u32>>,
    pub selected_plan: RwSignal<Option<String>>,
}

#[must_use]
pub fn today_iso() -> String {
    Utc::now().date_naive().format("%Y-%m-%d").to_string()
}

pub fn apply_theme_to_dom(theme: ThemeId) {
    if let Some(win) = web_sys::window()
        && let Some(doc) = win.document()
        && let Some(root) = doc.document_element()
    {
        let _ = root.set_attribute("data-theme", theme.as_str());
    }
    let _ = LocalStorage::set("taskia_theme", theme.as_str());
}

impl AppStore {
    #[must_use]
    pub fn hydrate() -> Self {
        let token: Option<String> = LocalStorage::get("taskia_token").ok();
        let user: Option<UserDto> = LocalStorage::get("taskia_user").ok();
        let username = user.as_ref().map(|u| u.username.as_str());

        let theme_raw: String =
            LocalStorage::get("taskia_theme").unwrap_or_else(|_| "dark".to_owned());
        let theme = ThemeId::parse(&theme_raw).unwrap_or(ThemeId::Dark);
        apply_theme_to_dom(theme);

        let habits: Vec<HabitDto> = LocalStorage::get("taskia_local_habits").unwrap_or_default();
        let programs: Vec<ProgramDto> =
            LocalStorage::get("taskia_local_programs").unwrap_or_else(|_| default_programs());
        let coaches: Vec<CoachProfileDto> =
            LocalStorage::get("taskia_local_coaches").unwrap_or_else(|_| default_coaches());
        let metrics: Option<MetricsSummaryDto> = LocalStorage::get("taskia_local_metrics").ok();
        let streak: StreakData = LocalStorage::get("taskia_streak").unwrap_or_default();
        let badges: Vec<Badge> =
            LocalStorage::get("taskia_badges").unwrap_or_else(|_| default_badges());

        let vision_key = username.map_or_else(
            || "taskia_vision_cards".to_owned(),
            |u| format!("taskia_vision_cards_{}", u.to_ascii_lowercase()),
        );
        let vision_cards: Vec<VisionCard> = LocalStorage::get(&vision_key)
            .or_else(|_| LocalStorage::get("taskia_vision_cards"))
            .unwrap_or_else(|_| default_vision_cards(username));

        let goals_key = username.map_or_else(
            || "taskia_goals_default".to_owned(),
            |u| format!("taskia_goals_{}", u.to_ascii_lowercase()),
        );
        let goals: Vec<BrianTracyGoal> =
            LocalStorage::get(&goals_key).unwrap_or_else(|_| default_brian_tracy_goals(username));

        let anxiety_assessments: Vec<AssessmentResult> =
            LocalStorage::get("taskia_anxiety_assessments").unwrap_or_default();
        let anxiety_logs: Vec<DailyAnxietyLog> =
            LocalStorage::get("taskia_anxiety_daily_logs").unwrap_or_default();
        let zen_sessions: Vec<ZenSessionRecord> =
            LocalStorage::get("taskia_zen_sessions_history").unwrap_or_default();
        let pending_queue: Vec<PendingAction> =
            LocalStorage::get("taskia_pending_sync_queue").unwrap_or_default();

        Self {
            auth_token: RwSignal::new(token),
            current_user: RwSignal::new(user),
            active_tab: RwSignal::new(ActiveTab::Today),
            active_modal: RwSignal::new(ActiveModal::None),
            theme: RwSignal::new(theme),
            is_online: RwSignal::new(true),
            is_syncing: RwSignal::new(false),
            toast_message: RwSignal::new(None),
            island_expanded: RwSignal::new(false),
            habits: RwSignal::new(habits),
            programs: RwSignal::new(programs),
            coaches: RwSignal::new(coaches),
            metrics: RwSignal::new(metrics),
            streak: RwSignal::new(streak),
            badges: RwSignal::new(badges),
            vision_cards: RwSignal::new(vision_cards),
            goals: RwSignal::new(goals),
            anxiety_assessments: RwSignal::new(anxiety_assessments),
            anxiety_logs: RwSignal::new(anxiety_logs),
            zen_sessions: RwSignal::new(zen_sessions),
            pending_queue: RwSignal::new(pending_queue),
            rest_timer_secs: RwSignal::new(None),
            selected_plan: RwSignal::new(None),
        }
    }

    pub fn notify(self, msg: impl Into<String>) {
        let text = msg.into();
        self.toast_message.set(Some(text.clone()));
        let toast = self.toast_message;
        wasm_bindgen_futures::spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(3500).await;
            if toast.get_untracked().as_deref() == Some(text.as_str()) {
                toast.set(None);
            }
        });
    }

    pub fn set_theme(self, next: ThemeId) {
        self.theme.set(next);
        apply_theme_to_dom(next);
        self.recompute_derived();
    }

    pub fn recompute_derived(self) {
        let habits = self.habits.get_untracked();
        let completed = habits
            .iter()
            .filter(|h| h.today_log.as_ref().is_some_and(|l| l.completed))
            .count();
        let today = Utc::now().date_naive();
        let last_date: Option<chrono::NaiveDate> =
            LocalStorage::get::<String>("taskia_last_streak_date")
                .ok()
                .and_then(|s| chrono::NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok());
        let (next_streak, next_date) = update_streak_if_qualified(
            self.streak.get_untracked(),
            last_date,
            today,
            completed,
            habits.len(),
        );
        self.streak.set(next_streak);
        let _ = LocalStorage::set("taskia_streak", next_streak);
        if let Some(d) = next_date {
            let _ = LocalStorage::set("taskia_last_streak_date", d.format("%Y-%m-%d").to_string());
        }

        let overall_sla = self
            .metrics
            .get_untracked()
            .map_or(85.0, |m| m.habits_meeting_sla_percent);
        let updated_badges = evaluate_badges(
            &self.badges.get_untracked(),
            &habits,
            next_streak,
            overall_sla,
            self.vision_cards.get_untracked().len(),
            self.theme.get_untracked(),
        );
        self.badges.set(updated_badges.clone());
        let _ = LocalStorage::set("taskia_badges", updated_badges);
    }

    pub fn save_vision_cards(self, cards: Vec<VisionCard>) {
        self.vision_cards.set(cards.clone());
        let key = self.current_user.get_untracked().map_or_else(
            || "taskia_vision_cards".to_owned(),
            |u| format!("taskia_vision_cards_{}", u.username.to_ascii_lowercase()),
        );
        let _ = LocalStorage::set(&key, &cards);
        let _ = LocalStorage::set("taskia_vision_cards", &cards);
        self.recompute_derived();
    }

    pub fn save_goals(self, goals: Vec<BrianTracyGoal>) {
        self.goals.set(goals.clone());
        let key = self.current_user.get_untracked().map_or_else(
            || "taskia_goals_default".to_owned(),
            |u| format!("taskia_goals_{}", u.username.to_ascii_lowercase()),
        );
        let _ = LocalStorage::set(&key, &goals);
    }

    pub fn record_assessment(self, result: AssessmentResult) {
        let mut list = self.anxiety_assessments.get_untracked();
        list.insert(0, result);
        list.truncate(30);
        self.anxiety_assessments.set(list.clone());
        let _ = LocalStorage::set("taskia_anxiety_assessments", &list);
    }

    pub fn record_daily_anxiety(self, log: DailyAnxietyLog) {
        let mut list = self.anxiety_logs.get_untracked();
        list.retain(|entry| entry.date != log.date);
        list.insert(0, log);
        list.truncate(60);
        self.anxiety_logs.set(list.clone());
        let _ = LocalStorage::set("taskia_anxiety_daily_logs", &list);
    }

    pub fn record_zen_session(self, session: ZenSessionRecord) {
        let mut list = self.zen_sessions.get_untracked();
        list.insert(0, session);
        list.truncate(100);
        self.zen_sessions.set(list.clone());
        let _ = LocalStorage::set("taskia_zen_sessions_history", &list);
    }

    pub fn logout(self) {
        LocalStorage::delete("taskia_token");
        LocalStorage::delete("taskia_user");
        self.auth_token.set(None);
        self.current_user.set(None);
        self.active_modal.set(ActiveModal::None);
    }

    pub fn refresh_all(self) {
        let Some(token) = self.auth_token.get_untracked() else {
            return;
        };
        self.is_syncing.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            // Replay any pending offline queue items first
            let queued = self.pending_queue.get_untracked();
            if !queued.is_empty() {
                let mut remaining = Vec::new();
                for act in queued {
                    if let Some(hid) = act.habit_id {
                        let req = ToggleTodayRequestDto {
                            date: Some(act.date.clone()),
                            step: act.step,
                            value: None,
                        };
                        if api::toggle_today(&token, hid, &req).await.is_err() {
                            remaining.push(act);
                        }
                    }
                }
                self.pending_queue.set(remaining.clone());
                let _ = LocalStorage::set("taskia_pending_sync_queue", &remaining);
            }

            match api::fetch_today_habits(&token).await {
                Ok(list) => {
                    self.is_online.set(true);
                    self.habits.set(list.clone());
                    let _ = LocalStorage::set("taskia_local_habits", &list);
                }
                Err(api::ApiError::Unauthorized) => {
                    self.logout();
                    self.is_syncing.set(false);
                    return;
                }
                Err(_) => {
                    self.is_online.set(false);
                }
            }

            if let Ok(progs) = api::fetch_programs().await {
                self.programs.set(progs.clone());
                let _ = LocalStorage::set("taskia_local_programs", &progs);
            }
            if let Ok(c) = api::fetch_coaches().await {
                self.coaches.set(c.clone());
                let _ = LocalStorage::set("taskia_local_coaches", &c);
            }
            if let Ok(m) = api::fetch_metrics(&token).await {
                self.current_user.set(Some(m.current_user.clone()));
                let _ = LocalStorage::set("taskia_user", &m.current_user);
                self.metrics.set(Some(m.clone()));
                let _ = LocalStorage::set("taskia_local_metrics", &m);
            }
            self.recompute_derived();
            self.is_syncing.set(false);
        });
    }

    pub fn toggle_habit_optimistic(self, habit_id: i64, step: Option<f64>) {
        let today = today_iso();
        let mut became_completed = false;
        let mut is_positive_step = false;

        let updated: Vec<HabitDto> = self
            .habits
            .get_untracked()
            .iter()
            .map(|h| {
                if h.id != habit_id {
                    return h.clone();
                }
                let was_done = h.today_log.as_ref().is_some_and(|l| l.completed);
                let next = match step {
                    Some(delta) => {
                        is_positive_step = delta > 0.0;
                        apply_local_series_step(h, delta, &today)
                    }
                    None => apply_local_toggle(h, &today),
                };
                if !was_done && next.today_log.as_ref().is_some_and(|l| l.completed) {
                    became_completed = true;
                }
                next
            })
            .collect();

        self.habits.set(updated.clone());
        let _ = LocalStorage::set("taskia_local_habits", &updated);
        self.recompute_derived();

        if became_completed {
            audio::play_celebration_chime();
            audio::vibrate_celebrate();
        } else {
            audio::vibrate_ms(14);
        }

        if is_positive_step {
            self.start_rest_timer(45);
        }

        let Some(token) = self.auth_token.get_untracked() else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let req = ToggleTodayRequestDto {
                date: Some(today.clone()),
                step,
                value: None,
            };
            if api::toggle_today(&token, habit_id, &req).await.is_ok() {
                self.is_online.set(true);
                if let Ok(m) = api::fetch_metrics(&token).await {
                    self.metrics.set(Some(m.clone()));
                    let _ = LocalStorage::set("taskia_local_metrics", &m);
                }
            } else {
                self.is_online.set(false);
                let mut q = self.pending_queue.get_untracked();
                q.push(PendingAction {
                    action_type: if step.is_some() {
                        "step_series".to_owned()
                    } else {
                        "toggle_today".to_owned()
                    },
                    habit_id: Some(habit_id),
                    step,
                    date: today,
                });
                self.pending_queue.set(q.clone());
                let _ = LocalStorage::set("taskia_pending_sync_queue", &q);
            }
        });
    }

    pub fn start_rest_timer(self, seconds: u32) {
        self.rest_timer_secs.set(Some(seconds));
    }

    pub fn enroll_program_action(self, program: ProgramDto) {
        let Some(token) = self.auth_token.get_untracked() else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(res) = api::enroll_program(&token, program.id).await {
                audio::play_celebration_chime();
                self.notify(res.message);
                self.refresh_all();
            } else {
                let mut list = self.habits.get_untracked();
                let base_id = Utc::now().timestamp_millis();
                let mut added = 0usize;
                for (idx, item) in program.items.iter().enumerate() {
                    let title = format!("[{}] {}", program.title, item.title);
                    if list.iter().any(|h| h.title == title) {
                        continue;
                    }
                    list.push(HabitDto {
                        id: base_id + idx as i64,
                        user: 0,
                        owner_username: self
                            .current_user
                            .get_untracked()
                            .map_or_else(|| "local".to_owned(), |u| u.username),
                        enrollment: None,
                        title,
                        description: item.description.clone(),
                        habit_type: item.habit_type,
                        target_value: item.target_value,
                        unit: item.unit.clone(),
                        estimated_minutes: item.estimated_minutes,
                        reminder_time: None,
                        frequency_type: FrequencyType::Daily,
                        days_of_week: "0,1,2,3,4,5,6".to_owned(),
                        day_offset: None,
                        weekly_target: 7,
                        sla_target_percent: 85,
                        active: true,
                        created_at: today_iso(),
                        today_log: None,
                        compliance_summary: ComplianceSummaryDto {
                            completed_last_7_days: 0,
                            scheduled_last_7_days: 7,
                            rate_percent: 0.0,
                            meets_sla: false,
                            history: vec![],
                        },
                        is_scheduled_today: true,
                        shared_with_usernames: vec![],
                        is_shared: false,
                        reset_on_miss: false,
                    });
                    added += 1;
                }
                self.habits.set(list.clone());
                let _ = LocalStorage::set("taskia_local_habits", &list);
                self.notify(format!(
                    "Modo offline: {added} hábitos cargados de '{}'",
                    program.title
                ));
            }
        });
    }

    /// Exports all `taskia_*` and `offline_*` keys from `localStorage` as a portable JSON backup.
    #[must_use]
    pub fn export_backup_json() -> String {
        let mut data = BTreeMap::new();
        if let Some(win) = web_sys::window()
            && let Ok(Some(storage)) = win.local_storage()
            && let Ok(len) = storage.length()
        {
            for idx in 0..len {
                if let Ok(Some(key)) = storage.key(idx)
                    && (key.starts_with("taskia_") || key.starts_with("offline_"))
                    && let Ok(Some(val)) = storage.get_item(&key)
                {
                    data.insert(key, val);
                }
            }
        }
        serde_json::json!({
            "version": 1,
            "app": "taskia",
            "exportedAt": Utc::now().to_rfc3339(),
            "data": data
        })
        .to_string()
    }

    /// Restores `taskia_*` and `offline_*` keys from a JSON backup string.
    pub fn import_backup_json(raw: &str) -> Result<usize, String> {
        let parsed: serde_json::Value =
            serde_json::from_str(raw).map_err(|_| "JSON de respaldo inválido".to_owned())?;
        let map = parsed
            .get("data")
            .and_then(|v| v.as_object())
            .ok_or_else(|| "El archivo no contiene el objeto 'data'".to_owned())?;

        let storage = web_sys::window()
            .and_then(|w| w.local_storage().ok())
            .flatten()
            .ok_or_else(|| "LocalStorage no disponible".to_owned())?;

        let mut count = 0usize;
        for (k, v) in map {
            if (k.starts_with("taskia_") || k.starts_with("offline_"))
                && let Some(val_str) = v.as_str()
            {
                let _ = storage.set_item(k, val_str);
                count += 1;
            }
        }
        Ok(count)
    }

    /// Helper to detect habit type or keywords for contextual launchers.
    #[must_use]
    pub fn is_numeric_habit(h: &HabitDto) -> bool {
        h.habit_type == HabitType::Numeric || h.unit.eq_ignore_ascii_case("series")
    }
}
