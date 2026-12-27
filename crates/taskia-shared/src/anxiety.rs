use serde::{Deserialize, Serialize};

use crate::dto::HabitDto;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssessmentKind {
    AnxietyGad7,
    MentalBurnout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnxietyDimension {
    Cognitive,
    Somatic,
    StressReactivity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeverityLevel {
    Minimal,
    Mild,
    Moderate,
    Severe,
}

impl SeverityLevel {
    #[must_use]
    pub const fn label_es(self) -> &'static str {
        match self {
            Self::Minimal => "Mínima / Óptima",
            Self::Mild => "Leve",
            Self::Moderate => "Moderada",
            Self::Severe => "Elevada / Crítica",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssessmentQuestion {
    pub id: u32,
    pub text: String,
    pub dimension: AnxietyDimension,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssessmentResult {
    pub id: String,
    pub kind: AssessmentKind,
    pub date: String,
    pub raw_score: u32,
    pub max_score: u32,
    pub normalized_score: u8,
    pub severity: SeverityLevel,
    pub cognitive_percent: u8,
    pub somatic_percent: u8,
    pub stress_percent: u8,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyAnxietyLog {
    pub date: String,
    pub score: u8,
    pub symptoms: Vec<String>,
    pub trigger: String,
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZenGameType {
    BubblePop,
    ColorFlow,
    ZenTrace,
    Grounding54321,
    PhysiologicalSigh,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZenSessionRecord {
    pub id: String,
    pub date: String,
    pub game_type: ZenGameType,
    pub duration_seconds: u32,
    pub metric_achieved: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnxietyCorrelation {
    pub has_enough_data: bool,
    pub high_sla_avg_anxiety: Option<f64>,
    pub low_sla_avg_anxiety: Option<f64>,
    pub relief_percent: Option<i32>,
    pub sample_days: usize,
}

pub const ANXIETY_SYMPTOMS: [&str; 10] = [
    "Mente acelerada",
    "Tensión en mandíbula/hombros",
    "Opresión en el pecho",
    "Dificultad para respirar profundo",
    "Fatiga mental",
    "Irritabilidad",
    "Procrastinación por agobio",
    "Insomnio / sueño ligero",
    "Nudo en el estómago",
    "Inquietud motora",
];

pub const ANXIETY_TRIGGERS: [&str; 9] = [
    "Sobrecarga laboral / entregas",
    "Exceso de pantallas / redes",
    "Falta de sueño",
    "Cafeína excesiva",
    "Incertidumbre financiera",
    "Conflictos interpersonales",
    "Perfeccionismo / autoexigencia",
    "Sin detonante claro",
    "Otro",
];

pub const ZEN_AFFIRMATIONS: [&str; 26] = [
    "Respiro calma, suelto el control",
    "Un paso firme basta hoy",
    "Mi mente se aquieta ahora",
    "No tengo que resolver todo hoy",
    "Estoy presente y a salvo",
    "El foco vence a la prisa",
    "Suelto la tensión de mis hombros",
    "Soy más grande que este pensamiento",
    "Mi sistema nervioso se regula",
    "El progreso vale más que la perfección",
    "Exhalo el ruido, inhalo claridad",
    "Confío en mi sistema diario",
    "Cada respiración reinicia mi mente",
    "Mi disciplina nace de la serenidad",
    "Merezco pausar y recargar",
    "Elijo acción tranquila sobre rumia",
    "Esto también pasará con calma",
    "Mi cuerpo sabe cómo relajarse",
    "Hoy cuido mi energía vital",
    "La paz mental es mi ventaja táctica",
    "Me trato con respeto y firmeza",
    "Observo el pensamiento y lo dejo ir",
    "Claridad, presencia y propósito",
    "Avanzo a mi ritmo sostenible",
    "Mi respiración es mi ancla",
    "Calma profunda, ejecución precisa",
];

/// Returns the GAD-7 (7 questions) or Burnout (5 questions) questionnaire.
#[must_use]
pub fn questions_for(_kind: AssessmentKind) -> Vec<AssessmentQuestion> {
    todo!("implement questions_for")
}

/// Evaluates an anxiety or burnout assessment from answer values (`0..=3`).
#[must_use]
pub fn evaluate_assessment(
    _kind: AssessmentKind,
    _answers: &[u8],
    _date_iso: &str,
    _id: &str,
) -> AssessmentResult {
    todo!("implement evaluate_assessment")
}

/// Computes cross-correlation between daily anxiety logs and 7-day habit SLA history.
#[must_use]
pub fn compute_sla_anxiety_correlation(
    _logs: &[DailyAnxietyLog],
    _habits: &[HabitDto],
) -> AnxietyCorrelation {
    todo!("implement compute_sla_anxiety_correlation")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn gad7_has_7_questions_and_burnout_has_5() {
        assert_eq!(questions_for(AssessmentKind::AnxietyGad7).len(), 7);
        assert_eq!(questions_for(AssessmentKind::MentalBurnout).len(), 5);
    }

    #[rstest]
    #[case(&[0, 0, 0, 0, 0, 0, 0], 0, SeverityLevel::Minimal)]
    #[case(&[1, 1, 1, 1, 1, 0, 0], 5, SeverityLevel::Mild)]
    #[case(&[2, 2, 2, 2, 1, 1, 0], 10, SeverityLevel::Moderate)]
    #[case(&[3, 3, 3, 2, 2, 2, 2], 17, SeverityLevel::Severe)]
    fn gad7_severity_thresholds(
        #[case] answers: &[u8],
        #[case] expected_raw: u32,
        #[case] expected_severity: SeverityLevel,
    ) {
        let res = evaluate_assessment(AssessmentKind::AnxietyGad7, answers, "2026-12-27", "a1");
        assert_eq!(res.raw_score, expected_raw);
        assert_eq!(res.max_score, 21);
        assert_eq!(res.severity, expected_severity);
    }

    #[test]
    fn burnout_generates_recommendations_for_high_dimensions() {
        let res = evaluate_assessment(
            AssessmentKind::MentalBurnout,
            &[3, 3, 3, 3, 3],
            "2026-12-27",
            "b1",
        );
        assert_eq!(res.severity, SeverityLevel::Severe);
        assert_eq!(res.normalized_score, 100);
        assert!(!res.recommendations.is_empty());
    }
}
