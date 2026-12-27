use serde::{Deserialize, Serialize};

use crate::domain::ThemeId;
use crate::dto::{HabitDto, StreakData};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Badge {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub unlocked: bool,
}

/// Returns the catalog of all 16 Taskia achievement badges.
#[must_use]
pub fn default_badges() -> Vec<Badge> {
    todo!("implement default_badges")
}

/// Evaluates badge unlock states from live habits, streak, vision card count, theme, and SLA.
#[must_use]
pub fn evaluate_badges(
    _existing: &[Badge],
    _habits: &[HabitDto],
    _streak: StreakData,
    _overall_sla: f64,
    _vision_cards_count: usize,
    _theme: ThemeId,
) -> Vec<Badge> {
    todo!("implement evaluate_badges")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_16_unique_badges() {
        let badges = default_badges();
        assert_eq!(badges.len(), 16);
        let ids: std::collections::HashSet<&str> =
            badges.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids.len(), 16);
    }

    #[test]
    fn unlocks_streak_theme_vision_and_sla_badges() {
        let base = default_badges();
        let evaluated = evaluate_badges(
            &base,
            &[],
            StreakData { current: 14, best: 14 },
            92.0,
            4,
            ThemeId::Saiyan,
        );
        let is_unlocked = |id: &str| {
            evaluated
                .iter()
                .find(|b| b.id == id)
                .is_some_and(|b| b.unlocked)
        };
        assert!(is_unlocked("week_streak"));
        assert!(is_unlocked("iron_will"));
        assert!(!is_unlocked("unstoppable_30"));
        assert!(is_unlocked("sla_guardian"));
        assert!(is_unlocked("visionary"));
        assert!(is_unlocked("saiyan_instinct"));
    }
}
