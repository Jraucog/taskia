use std::fmt;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Typed domain validation errors.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("invalid habit type: {0}")]
    InvalidHabitType(String),
    #[error("invalid frequency type: {0}")]
    InvalidFrequencyType(String),
    #[error("invalid coach tone: {0}")]
    InvalidCoachTone(String),
    #[error("invalid theme id: {0}")]
    InvalidThemeId(String),
    #[error("validation failed on field '{field}': {message}")]
    Validation { field: String, message: String },
}

/// Strongly typed user identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(pub i64);

/// Strongly typed habit identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HabitId(pub i64);

/// Strongly typed program identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProgramId(pub i64);

/// Strongly typed coach profile identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CoachId(pub i64);

/// Habit measurement kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HabitType {
    #[default]
    Boolean,
    Numeric,
}

impl HabitType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
            Self::Numeric => "numeric",
        }
    }

    pub fn parse(input: &str) -> Result<Self, DomainError> {
        match input.trim().to_ascii_lowercase().as_str() {
            "boolean" => Ok(Self::Boolean),
            "numeric" => Ok(Self::Numeric),
            other => Err(DomainError::InvalidHabitType(other.to_owned())),
        }
    }
}

impl fmt::Display for HabitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Habit scheduling cadence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FrequencyType {
    #[default]
    Daily,
    SpecificDays,
    WeeklyQuota,
}

impl FrequencyType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::SpecificDays => "specific_days",
            Self::WeeklyQuota => "weekly_quota",
        }
    }

    pub fn parse(input: &str) -> Result<Self, DomainError> {
        match input.trim().to_ascii_lowercase().as_str() {
            "daily" => Ok(Self::Daily),
            "specific_days" => Ok(Self::SpecificDays),
            "weekly_quota" => Ok(Self::WeeklyQuota),
            other => Err(DomainError::InvalidFrequencyType(other.to_owned())),
        }
    }
}

impl fmt::Display for FrequencyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Coach motivational tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CoachTone {
    #[default]
    DrillSergeant,
    StoicMentor,
    HighPerformance,
    EmpatheticCoach,
}

impl CoachTone {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DrillSergeant => "drill_sergeant",
            Self::StoicMentor => "stoic_mentor",
            Self::HighPerformance => "high_performance",
            Self::EmpatheticCoach => "empathetic_coach",
        }
    }

    #[must_use]
    pub const fn display_es(self) -> &'static str {
        match self {
            Self::DrillSergeant => "Sargento Estricto (Sin Excusas / Militar)",
            Self::StoicMentor => "Mentor Estoico (Filosófico / Firme y Sabio)",
            Self::HighPerformance => "Entrenador Élite (Enfoque Resultados / Atleta)",
            Self::EmpatheticCoach => "Coach Comprensivo (Positivo / Hábito Sostenible)",
        }
    }

    pub fn parse(input: &str) -> Result<Self, DomainError> {
        match input.trim().to_ascii_lowercase().as_str() {
            "drill_sergeant" => Ok(Self::DrillSergeant),
            "stoic_mentor" => Ok(Self::StoicMentor),
            "high_performance" => Ok(Self::HighPerformance),
            "empathetic_coach" => Ok(Self::EmpatheticCoach),
            other => Err(DomainError::InvalidCoachTone(other.to_owned())),
        }
    }
}

/// All 7 Taskia UI mental-state themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThemeId {
    #[default]
    #[serde(rename = "dark")]
    Dark,
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "cyberpunk")]
    Cyberpunk,
    #[serde(rename = "emerald")]
    Emerald,
    #[serde(rename = "dracula")]
    Dracula,
    #[serde(rename = "saiyan")]
    Saiyan,
    #[serde(rename = "saiyan-light")]
    SaiyanLight,
}

impl ThemeId {
    pub const ALL: [Self; 7] = [
        Self::Dark,
        Self::Light,
        Self::Saiyan,
        Self::SaiyanLight,
        Self::Emerald,
        Self::Dracula,
        Self::Cyberpunk,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Cyberpunk => "cyberpunk",
            Self::Emerald => "emerald",
            Self::Dracula => "dracula",
            Self::Saiyan => "saiyan",
            Self::SaiyanLight => "saiyan-light",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Oscuro Élite (Slate)",
            Self::Light => "Luz Diurna (Claro)",
            Self::Saiyan => "Saiyan Blue • Ultra Instinto",
            Self::SaiyanLight => "Saiyan Blue Divino (Claro)",
            Self::Emerald => "Bio-Hacking Esmeralda",
            Self::Dracula => "Drácula & Obsidiana",
            Self::Cyberpunk => "Cyberpunk Neón",
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Dark => "Concentración profunda y descanso visual.",
            Self::Light => "Máxima nitidez para exteriores y entrenamientos diurnos.",
            Self::Saiyan => "Aura celeste divina y plata pura para romper límites.",
            Self::SaiyanLight => "Claridad celestial diurna con acentos cian.",
            Self::Emerald => "Vitalidad, salud celular y longevidad.",
            Self::Dracula => "Refinamiento gótico con púrpuras profundos.",
            Self::Cyberpunk => "Pulso magenta y medianoche tecnológica.",
        }
    }

    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Dark => "🌙",
            Self::Light => "☀️",
            Self::Saiyan => "⚡",
            Self::SaiyanLight => "✨",
            Self::Emerald => "🧬",
            Self::Dracula => "🔮",
            Self::Cyberpunk => "🚀",
        }
    }

    pub fn parse(input: &str) -> Result<Self, DomainError> {
        match input.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(Self::Dark),
            "light" => Ok(Self::Light),
            "cyberpunk" => Ok(Self::Cyberpunk),
            "emerald" => Ok(Self::Emerald),
            "dracula" => Ok(Self::Dracula),
            "saiyan" => Ok(Self::Saiyan),
            "saiyan-light" => Ok(Self::SaiyanLight),
            other => Err(DomainError::InvalidThemeId(other.to_owned())),
        }
    }
}
