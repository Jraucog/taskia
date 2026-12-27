use chrono::NaiveDate;

use crate::domain::{FrequencyType, HabitType};
use crate::dto::{ComplianceSummaryDto, HabitDto, StreakData};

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
pub fn is_scheduled_on(_spec: &ScheduleSpec, _target_date: NaiveDate) -> bool {
    todo!("implement is_scheduled_on")
}

/// Computes the 7-day rolling SLA compliance summary ending on `today` (inclusive).
#[must_use]
pub fn calculate_compliance_summary(
    _spec: &ScheduleSpec,
    _logs: &[LogPoint],
    _sla_target_percent: i32,
    _today: NaiveDate,
) -> ComplianceSummaryDto {
    todo!("implement calculate_compliance_summary")
}

/// Computes log value and completion status for toggle, step, or explicit value updates.
#[must_use]
pub fn compute_toggle_outcome(
    _habit_type: HabitType,
    _target_value: f64,
    _current_value: f64,
    _current_completed: bool,
    _step: Option<f64>,
    _explicit_value: Option<f64>,
) -> ToggleOutcome {
    todo!("implement compute_toggle_outcome")
}

/// Checks if a sequential program enrollment missed any prior day before `today`.
#[must_use]
pub fn should_reset_sequential_enrollment(
    _start_date: NaiveDate,
    _today: NaiveDate,
    _day_offsets_with_completion: &[(i32, NaiveDate, bool)],
) -> bool {
    todo!("implement should_reset_sequential_enrollment")
}

/// Extracts `[Plan Name]` prefix from a habit title, if present.
#[must_use]
pub fn extract_plan_name(_title: &str) -> Option<&str> {
    todo!("implement extract_plan_name")
}

/// Strips leading `[Plan Name] ` prefix from a habit title.
#[must_use]
pub fn clean_habit_title(_title: &str) -> &str {
    todo!("implement clean_habit_title")
}

/// Normalizes text for accent-insensitive, case-insensitive search.
#[must_use]
pub fn normalize_search_text(_input: &str) -> String {
    todo!("implement normalize_search_text")
}

/// Updates streak data when daily completion percentage meets threshold (>= 80%).
#[must_use]
pub fn update_streak_if_qualified(
    _current: StreakData,
    _last_streak_date: Option<NaiveDate>,
    _today: NaiveDate,
    _completed_today: usize,
    _total_today: usize,
) -> (StreakData, Option<NaiveDate>) {
    todo!("implement update_streak_if_qualified")
}

/// Optimistically toggles a habit's local state for offline-first UI updates.
#[must_use]
pub fn apply_local_toggle(_habit: &HabitDto, _today_iso: &str) -> HabitDto {
    todo!("implement apply_local_toggle")
}

/// Optimistically steps a numeric habit's local value for offline-first UI updates.
#[must_use]
pub fn apply_local_series_step(_habit: &HabitDto, _step_delta: f64, _today_iso: &str) -> HabitDto {
    todo!("implement apply_local_series_step")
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
    #[case("0,2,4", d(2026, 12, 21), true)] // Monday (0)
    #[case("0,2,4", d(2026, 12, 22), false)] // Tuesday (1)
    #[case("0,2,4", d(2026, 12, 23), true)] // Wednesday (2)
    #[case("5,6", d(2026, 12, 27), true)] // Sunday (6)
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
            LogPoint { date: d(2026, 12, 27), value: 1.0, completed: true },
            LogPoint { date: d(2026, 12, 26), value: 1.0, completed: true },
            LogPoint { date: d(2026, 12, 25), value: 1.0, completed: true },
            LogPoint { date: d(2026, 12, 24), value: 1.0, completed: true },
            LogPoint { date: d(2026, 12, 23), value: 1.0, completed: true },
            LogPoint { date: d(2026, 12, 22), value: 1.0, completed: true },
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
        let (s1, d1) = update_streak_if_qualified(StreakData { current: 2, best: 2 }, None, today, 4, 5);
        assert_eq!(s1, StreakData { current: 3, best: 3 });
        assert_eq!(d1, Some(today));

        // Same day should not double-increment
        let (s2, d2) = update_streak_if_qualified(s1, d1, today, 5, 5);
        assert_eq!(s2, StreakData { current: 3, best: 3 });
        assert_eq!(d2, Some(today));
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
