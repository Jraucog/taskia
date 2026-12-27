use serde::{Deserialize, Serialize};

use crate::dto::{CoachProfileDto, HabitDto};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReactiveCoachContext {
    pub badge: String,
    pub message: String,
    pub is_shield_mode: bool,
    pub cta_label: String,
}

/// Returns the 3 official Taskia Coach profiles (David Goggins, Marco Aurelio, Kobe Mamba).
#[must_use]
pub fn default_coaches() -> Vec<CoachProfileDto> {
    todo!("implement default_coaches")
}

/// Computes the Dynamic Island reactive coaching context from current SLA and habit progress.
#[must_use]
pub fn reactive_coach_context(
    _coach: Option<&CoachProfileDto>,
    _habits: &[HabitDto],
    _sla_rate: f64,
) -> ReactiveCoachContext {
    todo!("implement reactive_coach_context")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_coaches_has_3_distinct_profiles() {
        let coaches = default_coaches();
        assert_eq!(coaches.len(), 3);
        assert_eq!(coaches[0].slug, "david-goggins");
        assert_eq!(coaches[1].slug, "marco-aurelio");
        assert_eq!(coaches[2].slug, "kobe-mamba");
    }

    #[test]
    fn activates_shield_mode_when_sla_below_80() {
        let coaches = default_coaches();
        let ctx = reactive_coach_context(Some(&coaches[0]), &[], 65.0);
        assert!(ctx.is_shield_mode);
        assert_eq!(ctx.badge, "MODO ESCUDO");
    }
}
