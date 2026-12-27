use chrono::{Datelike, Duration, NaiveDate};
use unicode_normalization::UnicodeNormalization;

use crate::domain::{FrequencyType, HabitType};
use crate::dto::{ComplianceSummaryDto, DayHistoryDto, HabitDto, HabitLogDto, StreakData};

/// Minimal scheduling metadata needed to determine whether a habit is scheduled on a date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleSpec {
    pub frequency_type: FrequencyType,
    pub days_of_week: String,
    pub enrollment_start_date: Option<NaiveDate>,
    pub day_offset: Option<i32>,
}

/// Minimal daily log entry used for SLA calculations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogPoint {
    pub date: NaiveDate,
    pub value: f64,
    pub completed: bool,
}

/// Result of computing a log mutation (boolean toggle, incremental step, or absolute value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToggleOutcome {
    pub value: f64,
    pub completed: bool,
}

/// Determines whether a habit is scheduled on `target_date`.
#[must_use]
pub fn is_scheduled_on(spec: &ScheduleSpec, target_date: NaiveDate) -> bool {
    // 1. Sequential program habits linked to an enrollment with a relative day_offset
    if let (Some(start_date), Some(offset)) = (spec.enrollment_start_date, spec.day_offset) {
        let prog_day = (target_date - start_date).num_days();
        return prog_day == i64::from(offset);
    }

    // 2. Specific days of the week (0=Monday .. 6=Sunday)
    match spec.frequency_type {
        FrequencyType::SpecificDays => {
            let weekday = target_date.weekday().num_days_from_monday();
            spec.days_of_week
                .split(',')
                .map(str::trim)
                .filter(|token| !token.is_empty())
                .filter_map(|token| token.parse::<u32>().ok())
                .any(|day| day == weekday)
        }
        FrequencyType::Daily | FrequencyType::WeeklyQuota => true,
    }
}

/// Computes the 7-day rolling SLA compliance summary ending on `today` (inclusive).
#[must_use]
pub fn calculate_compliance_summary(
    spec: &ScheduleSpec,
    logs: &[LogPoint],
    sla_target_percent: i32,
    today: NaiveDate,
) -> ComplianceSummaryDto {
    let mut completed_last_7_days = 0usize;
    let mut scheduled_last_7_days = 0usize;
    let mut history = Vec::with_capacity(7);

    for offset in (0..7).rev() {
        let day = today - Duration::days(offset);
        let log = logs.iter().find(|entry| entry.date == day);
        let completed = log.is_some_and(|entry| entry.completed);
        let value = log.map_or(0.0, |entry| entry.value);
        let scheduled = is_scheduled_on(spec, day);

        if completed {
            completed_last_7_days += 1;
        }
        if scheduled {
            scheduled_last_7_days += 1;
        }

        history.push(DayHistoryDto {
            date: day.format("%Y-%m-%d").to_string(),
            day_name: day.format("%a").to_string(),
            completed,
            scheduled,
            value,
        });
    }

    let denominator = scheduled_last_7_days.max(1) as f64;
    let raw_rate = ((completed_last_7_days as f64) / denominator) * 100.0;
    let rate_percent = ((raw_rate * 10.0).round() / 10.0).min(100.0);
    let meets_sla = rate_percent >= f64::from(sla_target_percent);

    ComplianceSummaryDto {
        completed_last_7_days,
        scheduled_last_7_days,
        rate_percent,
        meets_sla,
        history,
    }
}

/// Computes log value and completion status for toggle, step, or explicit value updates.
#[must_use]
pub fn compute_toggle_outcome(
    habit_type: HabitType,
    target_value: f64,
    current_value: f64,
    current_completed: bool,
    step: Option<f64>,
    explicit_value: Option<f64>,
) -> ToggleOutcome {
    let (value, raw_completed) = if let Some(delta) = step {
        let next_val = (((current_value + delta) * 10.0).round() / 10.0).max(0.0);
        (next_val, next_val >= target_value)
    } else if let Some(val) = explicit_value {
        let clamped = val.max(0.0);
        (clamped, clamped >= target_value)
    } else {
        let next_completed = !current_completed;
        let next_val = if next_completed { target_value } else { 0.0 };
        (next_val, next_completed)
    };

    let completed = match habit_type {
        HabitType::Boolean => raw_completed || value >= 1.0,
        HabitType::Numeric => value >= target_value,
    };

    ToggleOutcome { value, completed }
}

/// Checks if a sequential program enrollment missed any prior day before `today`.
#[must_use]
pub fn should_reset_sequential_enrollment(
    start_date: NaiveDate,
    today: NaiveDate,
    day_offsets_with_completion: &[(i32, NaiveDate, bool)],
) -> bool {
    let current_prog_day = (today - start_date).num_days();
    if current_prog_day <= 0 {
        return false;
    }

    for day_idx in 0..current_prog_day {
        let expected_date = start_date + Duration::days(day_idx);
        let expected_offset = i32::try_from(day_idx).unwrap_or(i32::MAX);
        if let Some((_, _, completed)) = day_offsets_with_completion
            .iter()
            .find(|(offset, date, _)| *offset == expected_offset && *date == expected_date)
            && !*completed
        {
            return true;
        }
    }
    false
}

/// Extracts `[Plan Name]` prefix from a habit title, if present.
#[must_use]
pub fn extract_plan_name(title: &str) -> Option<&str> {
    let rest = title.strip_prefix('[')?;
    let end_idx = rest.find(']')?;
    let plan = rest[..end_idx].trim();
    if plan.is_empty() { None } else { Some(plan) }
}

/// Strips leading `[Plan Name] ` prefix from a habit title.
#[must_use]
pub fn clean_habit_title(title: &str) -> &str {
    if let Some(rest) = title.strip_prefix('[')
        && let Some(end_idx) = rest.find(']')
    {
        return rest[end_idx + 1..].trim_start();
    }
    title
}

/// Normalizes text for accent-insensitive, case-insensitive search.
#[must_use]
pub fn normalize_search_text(input: &str) -> String {
    input
        .trim()
        .nfd()
        .filter(|ch| !('\u{0300}'..='\u{036F}').contains(ch))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Updates streak data when daily completion percentage meets threshold (>= 80%).
#[must_use]
pub fn update_streak_if_qualified(
    current: StreakData,
    last_streak_date: Option<NaiveDate>,
    today: NaiveDate,
    completed_today: usize,
    total_today: usize,
) -> (StreakData, Option<NaiveDate>) {
    if total_today == 0 || last_streak_date == Some(today) {
        return (current, last_streak_date);
    }

    let pct = (completed_today as f64 / total_today as f64) * 100.0;
    if pct >= 80.0 {
        let next_current = current.current.saturating_add(1);
        let next_best = current.best.max(next_current);
        (
            StreakData {
                current: next_current,
                best: next_best,
            },
            Some(today),
        )
    } else {
        (current, last_streak_date)
    }
}

/// Optimistically toggles a habit's local state for offline-first UI updates.
#[must_use]
pub fn apply_local_toggle(habit: &HabitDto, today_iso: &str) -> HabitDto {
    let mut updated = habit.clone();
    let was_completed = updated.today_log.as_ref().is_some_and(|log| log.completed);
    let next_completed = !was_completed;
    let next_value = if next_completed {
        updated.target_value
    } else {
        0.0
    };

    updated.today_log = Some(HabitLogDto {
        id: updated.today_log.as_ref().map_or(0, |l| l.id),
        habit: updated.id,
        date: today_iso.to_owned(),
        value: next_value,
        completed: next_completed,
        is_in_sla: next_completed,
        notes: updated
            .today_log
            .as_ref()
            .map_or_else(String::new, |l| l.notes.clone()),
    });

    let delta = if next_completed { 14.2 } else { -14.2 };
    let next_rate = (updated.compliance_summary.rate_percent + delta)
        .clamp(0.0, 100.0)
        .round();
    updated.compliance_summary.rate_percent = next_rate;
    let target = if updated.sla_target_percent > 0 {
        updated.sla_target_percent
    } else {
        85
    };
    updated.compliance_summary.meets_sla = next_rate >= f64::from(target);
    if next_completed {
        updated.compliance_summary.completed_last_7_days =
            (updated.compliance_summary.completed_last_7_days + 1).min(7);
    } else {
        updated.compliance_summary.completed_last_7_days = updated
            .compliance_summary
            .completed_last_7_days
            .saturating_sub(1);
    }

    updated
}

/// Optimistically steps a numeric habit's local value for offline-first UI updates.
#[must_use]
pub fn apply_local_series_step(habit: &HabitDto, step_delta: f64, today_iso: &str) -> HabitDto {
    let mut updated = habit.clone();
    let current_val = updated.today_log.as_ref().map_or(0.0, |log| log.value);
    let was_completed = updated.today_log.as_ref().is_some_and(|log| log.completed);
    let next_value = (((current_val + step_delta) * 10.0).round() / 10.0).max(0.0);
    let next_completed = next_value >= updated.target_value;

    updated.today_log = Some(HabitLogDto {
        id: updated.today_log.as_ref().map_or(0, |l| l.id),
        habit: updated.id,
        date: today_iso.to_owned(),
        value: next_value,
        completed: next_completed,
        is_in_sla: next_completed,
        notes: updated
            .today_log
            .as_ref()
            .map_or_else(String::new, |l| l.notes.clone()),
    });

    if next_completed != was_completed {
        let delta = if next_completed { 14.2 } else { -14.2 };
        let next_rate = (updated.compliance_summary.rate_percent + delta)
            .clamp(0.0, 100.0)
            .round();
        updated.compliance_summary.rate_percent = next_rate;
        let target = if updated.sla_target_percent > 0 {
            updated.sla_target_percent
        } else {
            85
        };
        updated.compliance_summary.meets_sla = next_rate >= f64::from(target);
        if next_completed {
            updated.compliance_summary.completed_last_7_days =
                (updated.compliance_summary.completed_last_7_days + 1).min(7);
        } else {
            updated.compliance_summary.completed_last_7_days = updated
                .compliance_summary
                .completed_last_7_days
                .saturating_sub(1);
        }
    }

    updated
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use rstest::rstest;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
    }

    #[test]
    fn daily_habit_is_always_scheduled() {
        let spec = ScheduleSpec {
            frequency_type: FrequencyType::Daily,
            days_of_week: "0,1,2,3,4,5,6".to_owned(),
            enrollment_start_date: None,
            day_offset: None,
        };
        assert!(is_scheduled_on(&spec, d(2026, 12, 27)));
    }

    #[rstest]
    #[case("0,2,4", d(2026, 12, 21), true)]
    #[case("0,2,4", d(2026, 12, 22), false)]
    #[case("0,2,4", d(2026, 12, 23), true)]
    #[case("5,6", d(2026, 12, 27), true)]
    fn specific_days_scheduling(
        #[case] days: &str,
        #[case] date: NaiveDate,
        #[case] expected: bool,
    ) {
        let spec = ScheduleSpec {
            frequency_type: FrequencyType::SpecificDays,
            days_of_week: days.to_owned(),
            enrollment_start_date: None,
            day_offset: None,
        };
        assert_eq!(is_scheduled_on(&spec, date), expected);
    }

    #[test]
    fn sequential_program_habit_scheduled_only_on_matching_offset() {
        let spec = ScheduleSpec {
            frequency_type: FrequencyType::Daily,
            days_of_week: "0,1,2,3,4,5,6".to_owned(),
            enrollment_start_date: Some(d(2026, 12, 20)),
            day_offset: Some(3),
        };
        assert!(!is_scheduled_on(&spec, d(2026, 12, 22)));
        assert!(is_scheduled_on(&spec, d(2026, 12, 23)));
        assert!(!is_scheduled_on(&spec, d(2026, 12, 24)));
    }

    #[test]
    fn seven_day_rolling_sla_computes_exact_rate_and_status() {
        let today = d(2026, 12, 27);
        let spec = ScheduleSpec {
            frequency_type: FrequencyType::Daily,
            days_of_week: "0,1,2,3,4,5,6".to_owned(),
            enrollment_start_date: None,
            day_offset: None,
        };
        let logs = vec![
            LogPoint {
                date: d(2026, 12, 27),
                value: 1.0,
                completed: true,
            },
            LogPoint {
                date: d(2026, 12, 26),
                value: 1.0,
                completed: true,
            },
            LogPoint {
                date: d(2026, 12, 25),
                value: 1.0,
                completed: true,
            },
            LogPoint {
                date: d(2026, 12, 24),
                value: 1.0,
                completed: true,
            },
            LogPoint {
                date: d(2026, 12, 23),
                value: 1.0,
                completed: true,
            },
            LogPoint {
                date: d(2026, 12, 22),
                value: 1.0,
                completed: true,
            },
        ];
        let summary = calculate_compliance_summary(&spec, &logs, 85, today);
        assert_eq!(summary.completed_last_7_days, 6);
        assert_eq!(summary.scheduled_last_7_days, 7);
        assert!((summary.rate_percent - 85.7).abs() < 0.05);
        assert!(summary.meets_sla);
        assert_eq!(summary.history.len(), 7);
        assert_eq!(summary.history[0].date, "2026-12-21");
        assert_eq!(summary.history[6].date, "2026-12-27");
    }

    #[test]
    fn sequential_enrollment_resets_when_previous_day_missed() {
        let start = d(2026, 12, 24);
        let today = d(2026, 12, 27);
        let statuses = vec![
            (0, d(2026, 12, 24), true),
            (1, d(2026, 12, 25), false),
            (2, d(2026, 12, 26), true),
        ];
        assert!(should_reset_sequential_enrollment(start, today, &statuses));
    }

    #[test]
    fn sequential_enrollment_does_not_reset_when_all_prior_days_completed() {
        let start = d(2026, 12, 24);
        let today = d(2026, 12, 27);
        let statuses = vec![
            (0, d(2026, 12, 24), true),
            (1, d(2026, 12, 25), true),
            (2, d(2026, 12, 26), true),
        ];
        assert!(!should_reset_sequential_enrollment(start, today, &statuses));
    }

    #[rstest]
    #[case("[Supermercado] Manzanas", Some("Supermercado"), "Manzanas")]
    #[case("[Plan 30D] Cardio Diario", Some("Plan 30D"), "Cardio Diario")]
    #[case("Beber Agua", None, "Beber Agua")]
    fn plan_extraction_and_title_cleaning(
        #[case] input: &str,
        #[case] expected_plan: Option<&str>,
        #[case] expected_clean: &str,
    ) {
        assert_eq!(extract_plan_name(input), expected_plan);
        assert_eq!(clean_habit_title(input), expected_clean);
    }

    #[rstest]
    #[case("Inglés Táctico & Repetición", "ingles tactico & repeticion")]
    #[case("  Respiración Fisiológica  ", "respiracion fisiologica")]
    #[case("Anki Ñandú", "anki nandu")]
    fn accent_insensitive_normalization(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(normalize_search_text(input), expected);
    }

    #[test]
    fn toggle_outcome_handles_boolean_step_and_value_modes() {
        let toggled = compute_toggle_outcome(HabitType::Boolean, 1.0, 0.0, false, None, None);
        assert!(toggled.completed);
        assert!((toggled.value - 1.0).abs() < f64::EPSILON);

        let stepped = compute_toggle_outcome(HabitType::Numeric, 4.0, 2.0, false, Some(1.0), None);
        assert!(!stepped.completed);
        assert!((stepped.value - 3.0).abs() < f64::EPSILON);

        let floored = compute_toggle_outcome(HabitType::Numeric, 4.0, 0.5, false, Some(-2.0), None);
        assert!((floored.value - 0.0).abs() < f64::EPSILON);

        let explicit =
            compute_toggle_outcome(HabitType::Numeric, 30.0, 0.0, false, None, Some(30.0));
        assert!(explicit.completed);
        assert!((explicit.value - 30.0).abs() < f64::EPSILON);
    }

    #[test]
    fn streak_increments_once_per_day_when_80_percent_reached() {
        let today = d(2026, 12, 27);
        let (s1, d1) = update_streak_if_qualified(
            StreakData {
                current: 2,
                best: 2,
            },
            None,
            today,
            4,
            5,
        );
        assert_eq!(
            s1,
            StreakData {
                current: 3,
                best: 3
            }
        );
        assert_eq!(d1, Some(today));

        let (s2, d2) = update_streak_if_qualified(s1, d1, today, 5, 5);
        assert_eq!(
            s2,
            StreakData {
                current: 3,
                best: 3
            }
        );
        assert_eq!(d2, Some(today));
    }

    #[test]
    fn local_toggle_and_series_step_update_state_immutably() {
        let habit = HabitDto {
            id: 7,
            user: 1,
            owner_username: "demo".to_owned(),
            enrollment: None,
            title: "TRX".to_owned(),
            description: String::new(),
            habit_type: HabitType::Numeric,
            target_value: 3.0,
            unit: "series".to_owned(),
            estimated_minutes: 10,
            reminder_time: None,
            frequency_type: FrequencyType::Daily,
            days_of_week: "0,1,2,3,4,5,6".to_owned(),
            day_offset: None,
            weekly_target: 7,
            sla_target_percent: 85,
            active: true,
            created_at: String::new(),
            today_log: None,
            compliance_summary: ComplianceSummaryDto {
                completed_last_7_days: 5,
                scheduled_last_7_days: 7,
                rate_percent: 71.0,
                meets_sla: false,
                history: vec![],
            },
            is_scheduled_today: true,
            shared_with_usernames: vec![],
            is_shared: false,
            reset_on_miss: false,
        };
        let toggled = apply_local_toggle(&habit, "2026-12-27");
        assert!(toggled.today_log.as_ref().is_some_and(|l| l.completed));
        assert!(toggled.compliance_summary.meets_sla);

        let stepped = apply_local_series_step(&habit, 3.0, "2026-12-27");
        assert!(stepped.today_log.as_ref().is_some_and(|l| l.completed));
        assert_eq!(stepped.compliance_summary.completed_last_7_days, 6);
    }

    proptest! {
        #[test]
        fn sla_rate_always_bounded_between_0_and_100(completed_days in 0usize..=7) {
            let today = NaiveDate::from_ymd_opt(2026, 12, 27).expect("valid date");
            let spec = ScheduleSpec {
                frequency_type: FrequencyType::Daily,
                days_of_week: "0,1,2,3,4,5,6".to_owned(),
                enrollment_start_date: None,
                day_offset: None,
            };
            let logs: Vec<LogPoint> = (0..completed_days)
                .map(|i| LogPoint {
                    date: today - chrono::Duration::days(i as i64),
                    value: 1.0,
                    completed: true,
                })
                .collect();
            let summary = calculate_compliance_summary(&spec, &logs, 85, today);
            prop_assert!(summary.rate_percent >= 0.0 && summary.rate_percent <= 100.0);
            prop_assert_eq!(summary.history.len(), 7);
        }

        #[test]
        fn normalized_search_has_no_uppercase_ascii(s in "[A-Za-z0-9 áéíóúÁÉÍÓÚñÑ]{0,40}") {
            let out = normalize_search_text(&s);
            prop_assert!(!out.chars().any(|c| c.is_ascii_uppercase()));
        }
    }
}
