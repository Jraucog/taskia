use serde::{Deserialize, Serialize};

use crate::dto::HabitDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillPillarStats {
    pub physical_xp: u32,
    pub cognitive_xp: u32,
    pub zen_xp: u32,
    pub discipline_xp: u32,
    pub physical_percent: u8,
    pub cognitive_percent: u8,
    pub zen_percent: u8,
    pub discipline_percent: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillTreeProfile {
    pub level: u32,
    pub rank_title: String,
    pub total_xp: u32,
    pub current_level_xp: u32,
    pub next_level_xp: u32,
    pub progress_percent: u8,
    pub next_rank_title: String,
    pub pillars: SkillPillarStats,
}

/// Calculates the 9-level RPG Skill Tree profile from active habits, streak days, and overall SLA.
#[must_use]
pub fn calculate_skill_tree(
    _habits: &[HabitDto],
    _streak_days: u32,
    _overall_sla_percent: f64,
) -> SkillTreeProfile {
    todo!("implement calculate_skill_tree")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{FrequencyType, HabitType};
    use crate::dto::{ComplianceSummaryDto, HabitLogDto};

    fn make_habit(title: &str, completed_7d: usize, today: bool, meets_sla: bool) -> HabitDto {
        HabitDto {
            id: 1,
            user: 1,
            owner_username: "demo".to_owned(),
            enrollment: None,
            title: title.to_owned(),
            description: String::new(),
            habit_type: HabitType::Boolean,
            target_value: 1.0,
            unit: String::new(),
            estimated_minutes: 5,
            reminder_time: None,
            frequency_type: FrequencyType::Daily,
            days_of_week: "0,1,2,3,4,5,6".to_owned(),
            day_offset: None,
            weekly_target: 7,
            sla_target_percent: 85,
            active: true,
            created_at: String::new(),
            today_log: if today {
                Some(HabitLogDto {
                    id: 1,
                    habit: 1,
                    date: "2026-12-27".to_owned(),
                    value: 1.0,
                    completed: true,
                    is_in_sla: true,
                    notes: String::new(),
                })
            } else {
                None
            },
            compliance_summary: ComplianceSummaryDto {
                completed_last_7_days: completed_7d,
                scheduled_last_7_days: 7,
                rate_percent: if meets_sla { 100.0 } else { 50.0 },
                meets_sla,
                history: vec![],
            },
            is_scheduled_today: true,
            shared_with_usernames: vec![],
            is_shared: false,
            reset_on_miss: false,
        }
    }

    #[test]
    fn zero_activity_starts_at_level_1_iniciado() {
        let profile = calculate_skill_tree(&[], 0, 0.0);
        assert_eq!(profile.level, 1);
        assert_eq!(profile.rank_title, "Iniciado de la Disciplina");
        assert_eq!(profile.total_xp, 0);
    }

    #[test]
    fn routes_xp_to_four_pillars_and_applies_brian_tracy_bonus() {
        let habits = vec![
            make_habit("Fuerza TRX", 4, true, true),          // 100 + 30 + 40 = 170 physical
            make_habit("Anki Vocabulario", 4, false, false),  // 100 cognitive
            make_habit("Respiración 4-7-8", 2, true, false),  // 80 zen
            make_habit("Reto Brian Tracy 10 Metas", 4, true, true), // 170 + 255 bonus = 425 discipline
        ];
        let profile = calculate_skill_tree(&habits, 3, 90.0);
        assert_eq!(profile.pillars.physical_xp, 170);
        assert_eq!(profile.pillars.cognitive_xp, 100);
        assert_eq!(profile.pillars.zen_xp, 80);
        // 170 + 255 + (3*35 = 105) + 120 = 650
        assert_eq!(profile.pillars.discipline_xp, 650);
        assert!(profile.level >= 3);
        assert_eq!(profile.pillars.discipline_percent, 100);
    }

    #[test]
    fn reaches_level_9_migatte_no_gokui_at_6200_xp() {
        let profile = calculate_skill_tree(&[], 180, 95.0);
        assert_eq!(profile.level, 9);
        assert!(profile.rank_title.contains("Migatte no Gokui"));
    }
}
