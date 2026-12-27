use serde::{Deserialize, Serialize};

use crate::dto::HabitDto;
use crate::sla::normalize_search_text;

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

const LEVEL_THRESHOLDS: [(u32, u32, &str); 9] = [
    (1, 0, "Iniciado de la Disciplina"),
    (2, 200, "Operador Consistente"),
    (3, 500, "Guerrero del Hábito"),
    (4, 950, "Especialista Táctico"),
    (5, 1550, "Bio-Hacker de Élite"),
    (6, 2350, "Maestro de Rendimiento"),
    (7, 3350, "Monje de Acero"),
    (8, 4600, "Soberano de la Voluntad"),
    (9, 6200, "Migatte no Gokui (Ultra Instinto)"),
];

const PHYSICAL_KEYWORDS: [&str; 11] = [
    "trx",
    "fuerza",
    "calistenia",
    "cardio",
    "pasos",
    "agua",
    "aquiles",
    "sentadilla",
    "movilidad",
    "caminar",
    "estiramiento",
];

const COGNITIVE_KEYWORDS: [&str; 9] = [
    "anki",
    "flashcard",
    "ingles",
    "lectura",
    "deep work",
    "codigo",
    "software",
    "vocabulario",
    "estudio",
];

const ZEN_KEYWORDS: [&str; 11] = [
    "respir",
    "suspiro",
    "ansiedad",
    "calma",
    "relax",
    "grounding",
    "bubble",
    "4-7-8",
    "zen",
    "medit",
    "sueno",
];

/// Calculates the 9-level RPG Skill Tree profile from active habits, streak days, and overall SLA.
#[must_use]
pub fn calculate_skill_tree(
    habits: &[HabitDto],
    streak_days: u32,
    overall_sla_percent: f64,
) -> SkillTreeProfile {
    let mut physical_xp: u32 = 0;
    let mut cognitive_xp: u32 = 0;
    let mut zen_xp: u32 = 0;
    let mut discipline_xp: u32 = 0;

    for habit in habits {
        let completed_7d =
            u32::try_from(habit.compliance_summary.completed_last_7_days).unwrap_or(7);
        let today_bonus: u32 = if habit.today_log.as_ref().is_some_and(|l| l.completed) {
            30
        } else {
            0
        };
        let sla_bonus: u32 = if habit.compliance_summary.meets_sla {
            40
        } else {
            0
        };
        let habit_xp = completed_7d.saturating_mul(25) + today_bonus + sla_bonus;
        let normalized = normalize_search_text(&habit.title);

        if PHYSICAL_KEYWORDS.iter().any(|kw| normalized.contains(kw)) {
            physical_xp = physical_xp.saturating_add(habit_xp);
        } else if COGNITIVE_KEYWORDS.iter().any(|kw| normalized.contains(kw)) {
            cognitive_xp = cognitive_xp.saturating_add(habit_xp);
        } else if ZEN_KEYWORDS.iter().any(|kw| normalized.contains(kw)) {
            zen_xp = zen_xp.saturating_add(habit_xp);
        } else {
            discipline_xp = discipline_xp.saturating_add(habit_xp);
        }

        if normalized.contains("brian tracy") || normalized.contains("10 meta") {
            let bonus = (f64::from(habit_xp) * 1.5).round() as u32;
            discipline_xp = discipline_xp.saturating_add(bonus);
        }
    }

    let streak_bonus = streak_days.saturating_mul(35);
    let sla_global_bonus = if overall_sla_percent >= 85.0 { 120 } else { 0 };
    discipline_xp = discipline_xp
        .saturating_add(streak_bonus)
        .saturating_add(sla_global_bonus);

    let total_xp = physical_xp
        .saturating_add(cognitive_xp)
        .saturating_add(zen_xp)
        .saturating_add(discipline_xp);

    let mut current_idx = 0usize;
    for (idx, (_, threshold, _)) in LEVEL_THRESHOLDS.iter().enumerate() {
        if total_xp >= *threshold {
            current_idx = idx;
        }
    }

    let (level, current_level_xp, rank_title) = LEVEL_THRESHOLDS[current_idx];
    let (next_level_xp, next_rank_title) =
        if let Some((_, next_xp, next_title)) = LEVEL_THRESHOLDS.get(current_idx + 1) {
            (*next_xp, (*next_title).to_owned())
        } else {
            (current_level_xp + 1500, "Maestría Infinita".to_owned())
        };

    let span = next_level_xp.saturating_sub(current_level_xp).max(1);
    let earned_in_level = total_xp.saturating_sub(current_level_xp);
    let progress_percent = ((f64::from(earned_in_level) / f64::from(span)) * 100.0)
        .clamp(0.0, 100.0)
        .round() as u8;

    let max_pillar = 100u32
        .max(physical_xp)
        .max(cognitive_xp)
        .max(zen_xp)
        .max(discipline_xp);

    let pct = |val: u32| -> u8 {
        ((f64::from(val) / f64::from(max_pillar)) * 100.0)
            .clamp(0.0, 100.0)
            .round() as u8
    };

    SkillTreeProfile {
        level,
        rank_title: rank_title.to_owned(),
        total_xp,
        current_level_xp,
        next_level_xp,
        progress_percent,
        next_rank_title,
        pillars: SkillPillarStats {
            physical_xp,
            cognitive_xp,
            zen_xp,
            discipline_xp,
            physical_percent: pct(physical_xp),
            cognitive_percent: pct(cognitive_xp),
            zen_percent: pct(zen_xp),
            discipline_percent: pct(discipline_xp),
        },
    }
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
            make_habit("Fuerza TRX", 4, true, true),
            make_habit("Anki Vocabulario", 4, false, false),
            make_habit("Respiración 4-7-8", 2, true, false),
            make_habit("Reto Brian Tracy 10 Metas", 4, true, true),
        ];
        let profile = calculate_skill_tree(&habits, 3, 90.0);
        assert_eq!(profile.pillars.physical_xp, 170);
        assert_eq!(profile.pillars.cognitive_xp, 100);
        assert_eq!(profile.pillars.zen_xp, 80);
        assert_eq!(profile.pillars.discipline_xp, 650);
        assert!(profile.level >= 3);
        assert_eq!(profile.pillars.discipline_percent, 100);
    }

    #[test]
    fn reaches_level_9_migatte_no_gokui_at_6200_xp() {
        let profile = calculate_skill_tree(&[], 180, 95.0);
        assert_eq!(profile.level, 9);
        assert!(profile.rank_title.contains("Migatte no Gokui"));
        assert_eq!(profile.next_rank_title, "Maestría Infinita");
    }
}
