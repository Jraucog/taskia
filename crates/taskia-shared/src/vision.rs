use serde::{Deserialize, Serialize};

use crate::dto::HabitDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisionCard {
    pub id: String,
    pub area: String,
    pub title: String,
    pub why: String,
    pub deadline: String,
    pub progress: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrianTracyGoal {
    pub id: u32,
    pub text: String,
    pub deadline: String,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrillMeCritique {
    pub is_valid_3p: bool,
    pub issues: Vec<String>,
    pub suggested_rewrite: String,
}

/// Returns default 4 Vision Board 3P cards tailored for Joshua or universal users.
#[must_use]
pub fn default_vision_cards(_username: Option<&str>) -> Vec<VisionCard> {
    todo!("implement default_vision_cards")
}

/// Returns default 10 Brian Tracy 3P goals tailored for Joshua or universal users.
#[must_use]
pub fn default_brian_tracy_goals(_username: Option<&str>) -> Vec<BrianTracyGoal> {
    todo!("implement default_brian_tracy_goals")
}

/// Evaluates a goal draft against the 4 deterministic Formula 3P rules (Personal, Present, Positive, Quantitative).
#[must_use]
pub fn evaluate_grill_me_3p(_draft: &str) -> GrillMeCritique {
    todo!("implement evaluate_grill_me_3p")
}

/// Links active habits to a VisionCard using category keywords and significant title tokens.
#[must_use]
pub fn link_habits_to_vision<'a>(
    _card: &VisionCard,
    _habits: &'a [HabitDto],
) -> Vec<&'a HabitDto> {
    todo!("implement link_habits_to_vision")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grill_me_catches_weak_negative_and_unmeasured_goals() {
        let critique = evaluate_grill_me_3p("Espero dejar de procrastinar y tratar de entrenar");
        assert!(!critique.is_valid_3p);
        assert!(critique.issues.len() >= 3);
        assert!(critique.suggested_rewrite.to_lowercase().starts_with("yo "));
    }

    #[test]
    fn grill_me_accepts_strong_3p_goal() {
        let critique = evaluate_grill_me_3p(
            "Yo entreno fuerza funcional 5 días a la semana con técnica de excelencia",
        );
        assert!(critique.is_valid_3p);
        assert!(critique.issues.is_empty());
    }

    #[test]
    fn default_goals_has_10_items_and_vision_has_4() {
        assert_eq!(default_brian_tracy_goals(Some("Joshua")).len(), 10);
        assert_eq!(default_brian_tracy_goals(Some("maria")).len(), 10);
        assert_eq!(default_vision_cards(Some("Joshua")).len(), 4);
        assert_eq!(default_vision_cards(Some("maria")).len(), 4);
    }
}
