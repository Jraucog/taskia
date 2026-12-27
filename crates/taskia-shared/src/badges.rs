use serde::{Deserialize, Serialize};

use crate::domain::ThemeId;
use crate::dto::{HabitDto, StreakData};
use crate::sla::normalize_search_text;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Badge {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub unlocked: bool,
}

fn badge(id: &str, name: &str, description: &str, icon: &str) -> Badge {
    Badge {
        id: id.to_owned(),
        name: name.to_owned(),
        description: description.to_owned(),
        icon: icon.to_owned(),
        unlocked: false,
    }
}

/// Returns the catalog of all 16 Taskia achievement badges.
#[must_use]
pub fn default_badges() -> Vec<Badge> {
    vec![
        badge(
            "first_check",
            "Primer Golpe",
            "Completa tu primer hábito diario.",
            "⚡",
        ),
        badge(
            "perfect_day",
            "Día Élite 100%",
            "Completa todas tus tareas programadas hoy.",
            "🏆",
        ),
        badge(
            "week_streak",
            "Racha 7 Días",
            "Mantén una racha de 7 días consecutivos.",
            "🔥",
        ),
        badge(
            "iron_will",
            "Voluntad de Hierro",
            "Alcanza 14 días consecutivos de disciplina.",
            "🛡️",
        ),
        badge(
            "unstoppable_30",
            "Imparable 30D",
            "Llega a 30 días seguidos sin rendirte.",
            "👑",
        ),
        badge(
            "centurion",
            "Centurión",
            "Supera los 100 registros históricos completados.",
            "⚔️",
        ),
        badge(
            "brian_tracy",
            "Cuaderno 21D",
            "Completa tu ritual diario de 10 metas 3P.",
            "✍️",
        ),
        badge(
            "zen_master",
            "Maestro Vagal",
            "Ejecuta una sesión de respiración o calma Zen.",
            "🧘",
        ),
        badge(
            "hydration_god",
            "Hidratación Celular",
            "Cumple tu meta de hidratación diaria.",
            "💧",
        ),
        badge(
            "trx_warrior",
            "Guerrero TRX",
            "Completa una rutina de fuerza funcional / TRX.",
            "💪",
        ),
        badge(
            "early_bird",
            "Amanecer SAVERS",
            "Cumple tu rutina matutina de enfoque.",
            "🌅",
        ),
        badge(
            "night_shield",
            "Escudo Nocturno",
            "Protege tu sueño con higiene circadiana.",
            "🌙",
        ),
        badge(
            "visionary",
            "Visionario 3P",
            "Construye al menos 3 metas en tu Vision Board.",
            "🧭",
        ),
        badge(
            "sla_guardian",
            "Guardián SLA 85%",
            "Sostén un SLA global igual o superior al 85%.",
            "📊",
        ),
        badge(
            "saiyan_instinct",
            "Ultra Instinto",
            "Activa el tema Saiyan Blue (Migatte no Gokui).",
            "🌀",
        ),
        badge(
            "spartan_mindset",
            "Mente Espartana",
            "Mantén 5 o más hábitos activos saludables.",
            "🏛️",
        ),
    ]
}

/// Evaluates badge unlock states from live habits, streak, vision card count, theme, and SLA.
#[must_use]
pub fn evaluate_badges(
    existing: &[Badge],
    habits: &[HabitDto],
    streak: StreakData,
    overall_sla: f64,
    vision_cards_count: usize,
    theme: ThemeId,
) -> Vec<Badge> {
    let base = if existing.len() == 16 {
        existing.to_vec()
    } else {
        default_badges()
    };

    let completed_today = habits
        .iter()
        .filter(|h| h.today_log.as_ref().is_some_and(|l| l.completed))
        .count();
    let healthy_count = habits
        .iter()
        .filter(|h| h.compliance_summary.meets_sla)
        .count();
    let total_7d: usize = habits
        .iter()
        .map(|h| h.compliance_summary.completed_last_7_days)
        .sum();

    let has_completed_matching = |keywords: &[&str]| -> bool {
        habits.iter().any(|h| {
            h.today_log.as_ref().is_some_and(|l| l.completed)
                && keywords
                    .iter()
                    .any(|kw| normalize_search_text(&h.title).contains(kw))
        })
    };

    base.into_iter()
        .map(|mut b| {
            let newly_unlocked = match b.id.as_str() {
                "first_check" => completed_today >= 1,
                "perfect_day" => !habits.is_empty() && completed_today == habits.len(),
                "week_streak" => streak.current >= 7 || streak.best >= 7,
                "iron_will" => streak.current >= 14 || streak.best >= 14,
                "unstoppable_30" => streak.current >= 30 || streak.best >= 30,
                "centurion" => total_7d >= 35 || streak.best >= 21,
                "brian_tracy" => has_completed_matching(&["brian tracy", "10 meta", "cuaderno"]),
                "zen_master" => has_completed_matching(&[
                    "respir",
                    "suspiro",
                    "4-7-8",
                    "zen",
                    "grounding",
                    "ansiedad",
                ]),
                "hydration_god" => has_completed_matching(&["agua", "hidrat"]),
                "trx_warrior" => {
                    has_completed_matching(&["trx", "fuerza", "calistenia", "sentadilla"])
                }
                "early_bird" => has_completed_matching(&["savers", "manana", "silencio", "medit"]),
                "night_shield" => has_completed_matching(&["sueno", "nocturn", "pantallas"]),
                "visionary" => vision_cards_count >= 3,
                "sla_guardian" => overall_sla >= 85.0,
                "saiyan_instinct" => matches!(theme, ThemeId::Saiyan | ThemeId::SaiyanLight),
                "spartan_mindset" => healthy_count >= 5,
                _ => false,
            };
            b.unlocked = b.unlocked || newly_unlocked;
            b
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_16_unique_badges() {
        let badges = default_badges();
        assert_eq!(badges.len(), 16);
        let ids: std::collections::HashSet<&str> = badges.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids.len(), 16);
    }

    #[test]
    fn unlocks_streak_theme_vision_and_sla_badges() {
        let base = default_badges();
        let evaluated = evaluate_badges(
            &base,
            &[],
            StreakData {
                current: 14,
                best: 14,
            },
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
