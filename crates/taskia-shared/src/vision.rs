use serde::{Deserialize, Serialize};

use crate::dto::HabitDto;
use crate::sla::normalize_search_text;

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

pub const VISION_AREAS: [&str; 4] = [
    "Cuerpo & Salud",
    "Software & Negocio",
    "Música & Arte",
    "Hogar & Entorno",
];

pub const GOAL_CATEGORIES: [&str; 12] = [
    "Físico & Salud",
    "Negocios & Software",
    "Finanzas",
    "Música & Arte",
    "Hogar & Familia",
    "Idiomas",
    "Mentalidad",
    "Carrera",
    "Productividad",
    "Viajes",
    "Relaciones",
    "Legado",
];

/// Returns default 4 Vision Board 3P cards tailored for Joshua or universal users.
#[must_use]
pub fn default_vision_cards(username: Option<&str>) -> Vec<VisionCard> {
    let is_joshua = username.is_none_or(|u| u.to_ascii_lowercase().contains("joshua"));
    if is_joshua {
        vec![
            VisionCard {
                id: "v-1".to_owned(),
                area: "Cuerpo & Salud".to_owned(),
                title: "Yo tengo un cuerpo atlético, tendones de acero y 12% de grasa corporal"
                    .to_owned(),
                why: "Energía celular sostenida, longevidad sin lesiones y ejemplo de disciplina diaria."
                    .to_owned(),
                deadline: "2026-12-31".to_owned(),
                progress: 35,
            },
            VisionCard {
                id: "v-2".to_owned(),
                area: "Software & Negocio".to_owned(),
                title: "Yo lidero productos de software de alto impacto y escalo ingresos recurrentes"
                    .to_owned(),
                why: "Libertad financiera, maestría técnica en ingeniería y creación de valor real."
                    .to_owned(),
                deadline: "2026-12-31".to_owned(),
                progress: 45,
            },
            VisionCard {
                id: "v-3".to_owned(),
                area: "Música & Arte".to_owned(),
                title: "Yo produzco y publico música profesional con sonido de clase mundial"
                    .to_owned(),
                why: "Expresión creativa auténtica y legado artístico innegociable.".to_owned(),
                deadline: "2026-11-30".to_owned(),
                progress: 25,
            },
            VisionCard {
                id: "v-4".to_owned(),
                area: "Hogar & Entorno".to_owned(),
                title: "Yo disfruto un hogar ordenado, sereno y en armonía familiar".to_owned(),
                why: "Paz mental diaria y entorno diseñado para el enfoque profundo.".to_owned(),
                deadline: "2026-12-31".to_owned(),
                progress: 50,
            },
        ]
    } else {
        vec![
            VisionCard {
                id: "v-u1".to_owned(),
                area: "Cuerpo & Salud".to_owned(),
                title: "Yo entreno fuerza funcional 4 veces por semana con vitalidad óptima"
                    .to_owned(),
                why: "Cuerpo resistente, claridad mental y energía duradera.".to_owned(),
                deadline: "2026-12-31".to_owned(),
                progress: 20,
            },
            VisionCard {
                id: "v-u2".to_owned(),
                area: "Software & Negocio".to_owned(),
                title: "Yo entrego proyectos de excelencia cada semana con foco profundo"
                    .to_owned(),
                why: "Crecimiento profesional acelerado y autonomía.".to_owned(),
                deadline: "2026-12-31".to_owned(),
                progress: 25,
            },
            VisionCard {
                id: "v-u3".to_owned(),
                area: "Música & Arte".to_owned(),
                title: "Yo dedico 30 minutos diarios a mi práctica creativa con excelencia"
                    .to_owned(),
                why: "Alimentar la mente creativa y construir obra propia.".to_owned(),
                deadline: "2026-12-31".to_owned(),
                progress: 15,
            },
            VisionCard {
                id: "v-u4".to_owned(),
                area: "Hogar & Entorno".to_owned(),
                title: "Yo mantengo un entorno limpio, sereno y libre de distracciones diario"
                    .to_owned(),
                why: "El orden externo sostiene la calma del sistema nervioso.".to_owned(),
                deadline: "2026-12-31".to_owned(),
                progress: 30,
            },
        ]
    }
}

/// Returns default 10 Brian Tracy 3P goals tailored for Joshua or universal users.
#[must_use]
pub fn default_brian_tracy_goals(username: Option<&str>) -> Vec<BrianTracyGoal> {
    let is_joshua = username.is_none_or(|u| u.to_ascii_lowercase().contains("joshua"));
    let items: [(&str, &str, &str); 10] = if is_joshua {
        [
            (
                "Yo entreno fuerza funcional y TRX con control excéntrico 4 días por semana.",
                "2026-12-31",
                "Físico & Salud",
            ),
            (
                "Yo mantengo un SLA de disciplina superior al 85% en mis hábitos diarios.",
                "2026-12-31",
                "Mentalidad",
            ),
            (
                "Yo lanzo y escalo productos SaaS y software de alto valor en producción.",
                "2026-12-31",
                "Negocios & Software",
            ),
            (
                "Yo domino el inglés técnico y de negocios practicando Anki SRS 15 min diarios.",
                "2026-12-31",
                "Idiomas",
            ),
            (
                "Yo genero ingresos crecientes y ahorro sistemáticamente cada mes.",
                "2026-12-31",
                "Finanzas",
            ),
            (
                "Yo produzco y termino tracks musicales con calidad de estudio cada trimestre.",
                "2026-11-30",
                "Música & Arte",
            ),
            (
                "Yo duermo 7.5 horas de sueño reparador respetando mi ritmo circadiano.",
                "2026-12-31",
                "Físico & Salud",
            ),
            (
                "Yo mantengo calma vagal y claridad mental usando respiración táctica diaria.",
                "2026-12-31",
                "Mentalidad",
            ),
            (
                "Yo cuido mi hogar, mi familia y mis relaciones con presencia plena.",
                "2026-12-31",
                "Hogar & Familia",
            ),
            (
                "Yo leo y aplico 12 libros clave de ingeniería, estrategia y rendimiento.",
                "2026-12-31",
                "Productividad",
            ),
        ]
    } else {
        [
            (
                "Yo mantengo un cuerpo fuerte, ágil y con alta energía cada día.",
                "2026-12-31",
                "Físico & Salud",
            ),
            (
                "Yo sostengo un SLA semanal mínimo de 85% en mis hábitos clave.",
                "2026-12-31",
                "Mentalidad",
            ),
            (
                "Yo ejecuto 2 horas de trabajo profundo sin distracciones cada jornada.",
                "2026-12-31",
                "Productividad",
            ),
            (
                "Yo construyo independencia financiera con disciplina mensual.",
                "2026-12-31",
                "Finanzas",
            ),
            (
                "Yo aprendo y practico inglés 15 minutos diarios con repetición espaciada.",
                "2026-12-31",
                "Idiomas",
            ),
            (
                "Yo protejo mi descanso con 7.5 horas de sueño de alta calidad.",
                "2026-12-31",
                "Físico & Salud",
            ),
            (
                "Yo practico respiración consciente y regulación de estrés todos los días.",
                "2026-12-31",
                "Mentalidad",
            ),
            (
                "Yo dedico tiempo semanal a mi proyecto creativo y desarrollo personal.",
                "2026-12-31",
                "Música & Arte",
            ),
            (
                "Yo mantengo mi hogar ordenado, funcional y sereno.",
                "2026-12-31",
                "Hogar & Familia",
            ),
            (
                "Yo cumplo mi reto de 21 días de escritura de metas sin excusas.",
                "2026-12-31",
                "Legado",
            ),
        ]
    };

    items
        .into_iter()
        .enumerate()
        .map(|(idx, (text, deadline, category))| BrianTracyGoal {
            id: u32::try_from(idx + 1).unwrap_or(1),
            text: text.to_owned(),
            deadline: deadline.to_owned(),
            category: category.to_owned(),
        })
        .collect()
}

/// Evaluates a goal draft against the 4 deterministic Formula 3P rules (Personal, Present, Positive, Quantitative).
#[must_use]
pub fn evaluate_grill_me_3p(draft: &str) -> GrillMeCritique {
    let trimmed = draft.trim();
    let normalized = normalize_search_text(trimmed);
    let mut issues = Vec::new();

    if !normalized.starts_with("yo ") {
        issues.push(
            "Regla Personal/Presente: comienza con 'Yo ...' en primera persona y tiempo presente."
                .to_owned(),
        );
    }

    let has_negative_word = normalized.split_whitespace().any(|w| w == "no")
        || normalized.contains("dejar de")
        || normalized.contains("evitar");
    if has_negative_word {
        issues.push(
            "Regla Positiva: evita formulaciones negativas ('no', 'dejar de', 'evitar'); declara lo que SÍ logras."
                .to_owned(),
        );
    }

    let weak_markers = ["intentar", "tratar", "espero", "quisiera"];
    if weak_markers.iter().any(|m| normalized.contains(m)) {
        issues.push(
            "Fuerza de Compromiso: elimina verbos débiles ('intentar', 'tratar', 'espero', 'quisiera')."
                .to_owned(),
        );
    }

    let has_metric = normalized.chars().any(|c| c.is_ascii_digit())
        || normalized.contains("diario")
        || normalized.contains("excelencia");
    if !has_metric {
        issues.push(
            "Métrica Cuantificable: incluye un número concreto, 'diario' o estándar de 'excelencia'."
                .to_owned(),
        );
    }

    let mut rewrite = trimmed.to_owned();
    for weak in [
        "Espero ",
        "espero ",
        "Quisiera ",
        "quisiera ",
        "tratar de ",
        "intentar ",
    ] {
        rewrite = rewrite.replace(weak, "");
    }
    for neg in ["dejar de ", "evitar "] {
        rewrite = rewrite.replace(neg, "superar ");
    }
    let rewrite = rewrite.trim().to_owned();
    let mut rewrite = if normalize_search_text(&rewrite).starts_with("yo ") {
        rewrite
    } else if rewrite.is_empty() {
        "Yo ejecuto mi objetivo clave diario con excelencia".to_owned()
    } else {
        format!("Yo {rewrite}")
    };

    if !has_metric {
        rewrite.push_str(" diario con excelencia");
    }

    GrillMeCritique {
        is_valid_3p: issues.is_empty(),
        issues,
        suggested_rewrite: rewrite,
    }
}

/// Links active habits to a `VisionCard` using category keywords and significant title tokens.
#[must_use]
pub fn link_habits_to_vision<'a>(card: &VisionCard, habits: &'a [HabitDto]) -> Vec<&'a HabitDto> {
    let area_norm = normalize_search_text(&card.area);
    let title_norm = normalize_search_text(&card.title);

    let area_keywords: &[&str] = if area_norm.contains("salud") || area_norm.contains("cuerpo") {
        &[
            "trx",
            "fuerza",
            "cardio",
            "agua",
            "sueno",
            "calistenia",
            "movilidad",
            "pasos",
            "nutricion",
        ]
    } else if area_norm.contains("software")
        || area_norm.contains("negocio")
        || area_norm.contains("carrera")
        || area_norm.contains("finanza")
    {
        &[
            "deep work",
            "software",
            "codigo",
            "anki",
            "ingles",
            "productividad",
            "brian tracy",
            "meta",
        ]
    } else if area_norm.contains("musica")
        || area_norm.contains("arte")
        || area_norm.contains("creativ")
    {
        &[
            "musica",
            "creativ",
            "arte",
            "instrumento",
            "track",
            "audio",
            "escritura",
        ]
    } else {
        &[
            "hogar", "casa", "orden", "respir", "ansiedad", "zen", "calma", "familia", "savers",
        ]
    };

    let title_tokens: Vec<&str> = title_norm
        .split_whitespace()
        .filter(|tok| tok.len() > 4)
        .collect();

    habits
        .iter()
        .filter(|habit| {
            let h_norm = normalize_search_text(&habit.title);
            area_keywords.iter().any(|kw| h_norm.contains(kw))
                || title_tokens.iter().any(|tok| h_norm.contains(tok))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{FrequencyType, HabitType};
    use crate::dto::ComplianceSummaryDto;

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
        assert_eq!(critique.issues.len(), 0);
    }

    #[test]
    fn default_goals_has_10_items_and_vision_has_4() {
        assert_eq!(default_brian_tracy_goals(Some("Joshua")).len(), 10);
        assert_eq!(default_brian_tracy_goals(Some("maria")).len(), 10);
        assert_eq!(default_vision_cards(Some("Joshua")).len(), 4);
        assert_eq!(default_vision_cards(Some("maria")).len(), 4);
    }

    #[test]
    fn links_relevant_habits_to_health_vision_card() {
        let card = default_vision_cards(Some("Joshua")).remove(0);
        let h = HabitDto {
            id: 1,
            user: 1,
            owner_username: "Joshua".to_owned(),
            enrollment: None,
            title: "[TRX] Fuerza tren inferior".to_owned(),
            description: String::new(),
            habit_type: HabitType::Numeric,
            target_value: 3.0,
            unit: "series".to_owned(),
            estimated_minutes: 20,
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
        };
        assert_eq!(link_habits_to_vision(&card, &[h]).len(), 1);
    }
}
