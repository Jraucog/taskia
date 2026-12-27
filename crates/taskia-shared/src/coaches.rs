use serde::{Deserialize, Serialize};

use crate::domain::CoachTone;
use crate::dto::{CoachProfileDto, HabitDto};
use crate::sla::clean_habit_title;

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
    vec![
        CoachProfileDto {
            id: 1,
            name: "Sargento David (Cero Excusas)".to_owned(),
            slug: "david-goggins".to_owned(),
            tone: CoachTone::DrillSergeant,
            tone_display: CoachTone::DrillSergeant.display_es().to_owned(),
            avatar_emoji: "🔥".to_owned(),
            bio: "Entrenamiento de dureza mental extrema. Sin excusas, ejecución implacable incluso cuando no tienes ganas.".to_owned(),
            morning_quote: "¿Quién va a cargar los botes hoy? Nadie vendrá a salvarte. ¡Ejecuta tu primer hábito ahora!".to_owned(),
            midday_reminder: "El reloj corre y tu mente busca comodidad. Demuestra quién manda y marca tu siguiente tarea.".to_owned(),
            evening_warning: "No te acuestes debiéndote disciplina. Cierra tu SLA hoy o acepta la mediocridad.".to_owned(),
        },
        CoachProfileDto {
            id: 2,
            name: "Marco Aurelio (Estoico)".to_owned(),
            slug: "marco-aurelio".to_owned(),
            tone: CoachTone::StoicMentor,
            tone_display: CoachTone::StoicMentor.display_es().to_owned(),
            avatar_emoji: "🏛️".to_owned(),
            bio: "Sabiduría estoica práctica: calma inquebrantable, foco en lo que controlas y virtud diaria.".to_owned(),
            morning_quote: "Al amanecer recuerda: tienes poder sobre tu mente, no sobre eventos externos. Cumple tu deber con serenidad.".to_owned(),
            midday_reminder: "Vuelve al momento presente. Una acción bien hecha vale más que mil intenciones dispersas.".to_owned(),
            evening_warning: "Antes de descansar, examina tu jornada: completa lo pendiente con calma y rectitud.".to_owned(),
        },
        CoachProfileDto {
            id: 3,
            name: "Mamba Mentality (Alto Rendimiento)".to_owned(),
            slug: "kobe-mamba".to_owned(),
            tone: CoachTone::HighPerformance,
            tone_display: CoachTone::HighPerformance.display_es().to_owned(),
            avatar_emoji: "🐍".to_owned(),
            bio: "Obsesión por el detalle, mejora marginal diaria y mentalidad competitiva de campeonato.".to_owned(),
            morning_quote: "La grandeza no es un evento, es la repetición obsesiva de lo básico. Gana la mañana.".to_owned(),
            midday_reminder: "Los campeones entrenan cuando nadie mira. Mantén tu SLA en zona de élite.".to_owned(),
            evening_warning: "El trabajo no termina hasta que el trabajo está hecho. Cierra el día con excelencia.".to_owned(),
        },
    ]
}

/// Computes the Dynamic Island reactive coaching context from current SLA and habit progress.
#[must_use]
pub fn reactive_coach_context(
    coach: Option<&CoachProfileDto>,
    habits: &[HabitDto],
    sla_rate: f64,
) -> ReactiveCoachContext {
    let completed = habits
        .iter()
        .filter(|h| h.today_log.as_ref().is_some_and(|l| l.completed))
        .count();
    let pending: Vec<&HabitDto> = habits
        .iter()
        .filter(|h| !h.today_log.as_ref().is_some_and(|l| l.completed))
        .collect();

    if sla_rate < 80.0 {
        return ReactiveCoachContext {
            badge: "MODO ESCUDO".to_owned(),
            message: coach.map_or_else(
                || {
                    "Tu SLA está bajo 80%. Completa 1 tarea de 5 min para blindar tu inercia."
                        .to_owned()
                },
                |c| format!("SLA en alerta ({sla_rate:.0}%). {}", c.evening_warning),
            ),
            is_shield_mode: true,
            cta_label: "Activar Escudo (5m)".to_owned(),
        };
    }

    if pending.is_empty() && !habits.is_empty() {
        return ReactiveCoachContext {
            badge: "DÍA ÉLITE".to_owned(),
            message: "¡100% de tareas completadas hoy! Disciplina matemática cumplida.".to_owned(),
            is_shield_mode: false,
            cta_label: "Sesión de Enfoque".to_owned(),
        };
    }

    if completed > 0
        && let Some(next_habit) = pending.first()
    {
        return ReactiveCoachContext {
            badge: "EN FLUJO".to_owned(),
            message: format!(
                "Llevas {completed}/{} hoy. Siguiente objetivo: {}.",
                habits.len(),
                clean_habit_title(&next_habit.title)
            ),
            is_shield_mode: false,
            cta_label: "Entrar en Foco".to_owned(),
        };
    }

    ReactiveCoachContext {
        badge: "LISTO PARA ACCIÓN".to_owned(),
        message: coach.map_or_else(
            || "¡Despierta! Hoy es el día para mover la aguja.".to_owned(),
            |c| c.morning_quote.clone(),
        ),
        is_shield_mode: false,
        cta_label: "Iniciar Enfoque".to_owned(),
    }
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
