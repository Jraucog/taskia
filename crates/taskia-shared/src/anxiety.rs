use std::collections::HashMap;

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

pub const ANSWER_OPTIONS_ES: [(u8, &str); 4] = [
    (0, "Nunca o casi nunca"),
    (1, "Varios días"),
    (2, "Más de la mitad de los días"),
    (3, "Casi todos los días"),
];

/// Returns the GAD-7 (7 questions) or Burnout (5 questions) questionnaire.
#[must_use]
pub fn questions_for(kind: AssessmentKind) -> Vec<AssessmentQuestion> {
    match kind {
        AssessmentKind::AnxietyGad7 => vec![
            AssessmentQuestion {
                id: 1,
                text: "Sentirse nervioso/a, ansioso/a o con los nervios de punta".to_owned(),
                dimension: AnxietyDimension::StressReactivity,
                explanation: "Mide hiperactivación del sistema simpático.".to_owned(),
            },
            AssessmentQuestion {
                id: 2,
                text: "No poder dejar de preocuparse o controlar la preocupación".to_owned(),
                dimension: AnxietyDimension::Cognitive,
                explanation: "Evalúa rumia mental persistente.".to_owned(),
            },
            AssessmentQuestion {
                id: 3,
                text: "Preocuparse demasiado por diferentes cosas a la vez".to_owned(),
                dimension: AnxietyDimension::Cognitive,
                explanation: "Mide sobrecarga cognitiva y dispersión.".to_owned(),
            },
            AssessmentQuestion {
                id: 4,
                text: "Dificultad para relajarse física o mentalmente".to_owned(),
                dimension: AnxietyDimension::Somatic,
                explanation: "Indica tono vagal bajo y tensión muscular sostenida.".to_owned(),
            },
            AssessmentQuestion {
                id: 5,
                text: "Estar tan inquieto/a que resulta difícil permanecer tranquilo/a".to_owned(),
                dimension: AnxietyDimension::Somatic,
                explanation: "Evalúa activación somática y agitación motora.".to_owned(),
            },
            AssessmentQuestion {
                id: 6,
                text: "Enfadarse o irritarse con facilidad".to_owned(),
                dimension: AnxietyDimension::StressReactivity,
                explanation: "Refleja fatiga de corteza prefrontal ante estrés acumulado."
                    .to_owned(),
            },
            AssessmentQuestion {
                id: 7,
                text: "Sentir miedo, como si algo terrible pudiera suceder".to_owned(),
                dimension: AnxietyDimension::Cognitive,
                explanation: "Mide anticipación catastrófica.".to_owned(),
            },
        ],
        AssessmentKind::MentalBurnout => vec![
            AssessmentQuestion {
                id: 101,
                text: "Despertar ya con sensación de agotamiento físico o mental".to_owned(),
                dimension: AnxietyDimension::Somatic,
                explanation: "Señal clásica de deuda de recuperación profunda.".to_owned(),
            },
            AssessmentQuestion {
                id: 102,
                text: "Sentir niebla mental o dificultad para concentrarse en bloques profundos"
                    .to_owned(),
                dimension: AnxietyDimension::Cognitive,
                explanation: "Evalúa saturación de memoria de trabajo.".to_owned(),
            },
            AssessmentQuestion {
                id: 103,
                text: "Procrastinar tareas simples por sensación de saturación".to_owned(),
                dimension: AnxietyDimension::Cognitive,
                explanation: "Mecanismo de defensa ante sobrecarga ejecutiva.".to_owned(),
            },
            AssessmentQuestion {
                id: 104,
                text: "Reaccionar con cinismo o desconexión ante metas que antes motivaban"
                    .to_owned(),
                dimension: AnxietyDimension::StressReactivity,
                explanation: "Indicador temprano de agotamiento dopamínico.".to_owned(),
            },
            AssessmentQuestion {
                id: 105,
                text: "Sentir presión constante por producir incluso en tiempo de descanso"
                    .to_owned(),
                dimension: AnxietyDimension::StressReactivity,
                explanation: "Mide hipervigilancia de rendimiento.".to_owned(),
            },
        ],
    }
}

/// Evaluates an anxiety or burnout assessment from answer values (`0..=3`).
#[must_use]
pub fn evaluate_assessment(
    kind: AssessmentKind,
    answers: &[u8],
    date_iso: &str,
    id: &str,
) -> AssessmentResult {
    let questions = questions_for(kind);
    let max_score = u32::try_from(questions.len()).unwrap_or(1) * 3;
    let mut raw_score: u32 = 0;

    let mut cog_sum: u32 = 0;
    let mut cog_max: u32 = 0;
    let mut som_sum: u32 = 0;
    let mut som_max: u32 = 0;
    let mut str_sum: u32 = 0;
    let mut str_max: u32 = 0;

    for (idx, q) in questions.iter().enumerate() {
        let val = u32::from(answers.get(idx).copied().unwrap_or(0).min(3));
        raw_score += val;
        match q.dimension {
            AnxietyDimension::Cognitive => {
                cog_sum += val;
                cog_max += 3;
            }
            AnxietyDimension::Somatic => {
                som_sum += val;
                som_max += 3;
            }
            AnxietyDimension::StressReactivity => {
                str_sum += val;
                str_max += 3;
            }
        }
    }

    let normalized_score = ((f64::from(raw_score) / f64::from(max_score.max(1))) * 100.0)
        .clamp(0.0, 100.0)
        .round() as u8;

    let severity = match kind {
        AssessmentKind::AnxietyGad7 => match raw_score {
            0..=4 => SeverityLevel::Minimal,
            5..=9 => SeverityLevel::Mild,
            10..=14 => SeverityLevel::Moderate,
            _ => SeverityLevel::Severe,
        },
        AssessmentKind::MentalBurnout => match normalized_score {
            0..=25 => SeverityLevel::Minimal,
            26..=50 => SeverityLevel::Mild,
            51..=75 => SeverityLevel::Moderate,
            _ => SeverityLevel::Severe,
        },
    };

    let dim_pct = |sum: u32, max: u32| -> u8 {
        if max == 0 {
            return 0;
        }
        ((f64::from(sum) / f64::from(max)) * 100.0)
            .clamp(0.0, 100.0)
            .round() as u8
    };

    let cognitive_percent = dim_pct(cog_sum, cog_max);
    let somatic_percent = dim_pct(som_sum, som_max);
    let stress_percent = dim_pct(str_sum, str_max);

    let mut recommendations = Vec::new();
    if cognitive_percent >= 50 {
        recommendations.push(
            "Interrumpe la rumia con 3 min de Zen Bubble Pop o descarga mental en papel."
                .to_owned(),
        );
    }
    if somatic_percent >= 50 {
        recommendations.push(
            "Activa el nervio vago con Suspiro Fisiológico (2 inhalaciones + exhalación larga) y Grounding 5-4-3-2-1."
                .to_owned(),
        );
    }
    if stress_percent >= 50 {
        recommendations.push(
            "Activa Modo Escudo hoy: reduce el día a 1 tarea esencial de 5 min y corta pantallas 45 min antes de dormir."
                .to_owned(),
        );
    }
    if recommendations.is_empty() {
        recommendations.push(
            "Estado basal regulado: mantén tu respiración preventiva diaria y tu piso SLA de 85%."
                .to_owned(),
        );
    }

    AssessmentResult {
        id: id.to_owned(),
        kind,
        date: date_iso.to_owned(),
        raw_score,
        max_score,
        normalized_score,
        severity,
        cognitive_percent,
        somatic_percent,
        stress_percent,
        recommendations,
    }
}

/// Computes cross-correlation between daily anxiety logs and 7-day habit SLA history.
#[must_use]
pub fn compute_sla_anxiety_correlation(
    logs: &[DailyAnxietyLog],
    habits: &[HabitDto],
) -> AnxietyCorrelation {
    let mut per_day_counts: HashMap<&str, (usize, usize)> = HashMap::new();
    for habit in habits {
        for day in &habit.compliance_summary.history {
            let entry = per_day_counts.entry(day.date.as_str()).or_insert((0, 0));
            if day.scheduled {
                entry.1 += 1;
            }
            if day.completed {
                entry.0 += 1;
            }
        }
    }

    let mut high_sla_scores = Vec::new();
    let mut low_sla_scores = Vec::new();

    for log in logs {
        if let Some(&(completed, scheduled)) = per_day_counts.get(log.date.as_str())
            && scheduled > 0
        {
            let rate = (completed as f64 / scheduled as f64) * 100.0;
            if rate >= 60.0 {
                high_sla_scores.push(f64::from(log.score));
            } else {
                low_sla_scores.push(f64::from(log.score));
            }
        }
    }

    let sample_days = high_sla_scores.len() + low_sla_scores.len();
    let avg = |vals: &[f64]| -> Option<f64> {
        if vals.is_empty() {
            None
        } else {
            let mean = vals.iter().sum::<f64>() / vals.len() as f64;
            Some((mean * 10.0).round() / 10.0)
        }
    };

    let high_sla_avg_anxiety = avg(&high_sla_scores);
    let low_sla_avg_anxiety = avg(&low_sla_scores);

    let relief_percent = match (high_sla_avg_anxiety, low_sla_avg_anxiety) {
        (Some(high), Some(low)) if low > 0.0 && high < low => {
            Some((((low - high) / low) * 100.0).round() as i32)
        }
        _ => None,
    };

    AnxietyCorrelation {
        has_enough_data: high_sla_avg_anxiety.is_some() && low_sla_avg_anxiety.is_some(),
        high_sla_avg_anxiety,
        low_sla_avg_anxiety,
        relief_percent,
        sample_days,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{FrequencyType, HabitType};
    use crate::dto::{ComplianceSummaryDto, DayHistoryDto};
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
        assert_eq!(res.recommendations.len(), 3);
    }

    #[test]
    fn correlation_detects_anxiety_relief_on_high_sla_days() {
        let habit = HabitDto {
            id: 1,
            user: 1,
            owner_username: "demo".to_owned(),
            enrollment: None,
            title: "Cardio".to_owned(),
            description: String::new(),
            habit_type: HabitType::Boolean,
            target_value: 1.0,
            unit: String::new(),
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
                completed_last_7_days: 1,
                scheduled_last_7_days: 2,
                rate_percent: 50.0,
                meets_sla: false,
                history: vec![
                    DayHistoryDto {
                        date: "2026-12-26".to_owned(),
                        day_name: "Sat".to_owned(),
                        completed: true,
                        scheduled: true,
                        value: 1.0,
                    },
                    DayHistoryDto {
                        date: "2026-12-27".to_owned(),
                        day_name: "Sun".to_owned(),
                        completed: false,
                        scheduled: true,
                        value: 0.0,
                    },
                ],
            },
            is_scheduled_today: true,
            shared_with_usernames: vec![],
            is_shared: false,
            reset_on_miss: false,
        };
        let logs = vec![
            DailyAnxietyLog {
                date: "2026-12-26".to_owned(),
                score: 3,
                symptoms: vec![],
                trigger: String::new(),
                notes: String::new(),
            },
            DailyAnxietyLog {
                date: "2026-12-27".to_owned(),
                score: 6,
                symptoms: vec![],
                trigger: String::new(),
                notes: String::new(),
            },
        ];
        let corr = compute_sla_anxiety_correlation(&logs, &[habit]);
        assert!(corr.has_enough_data);
        assert_eq!(corr.relief_percent, Some(50));
    }
}
