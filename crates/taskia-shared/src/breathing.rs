use serde::{Deserialize, Serialize};

use crate::sla::normalize_search_text;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreathingProtocol {
    Box4444,
    PhysiologicalSigh,
    Method478,
}

impl BreathingProtocol {
    #[must_use]
    pub const fn label_es(self) -> &'static str {
        match self {
            Self::Box4444 => "Box Breathing 4-4-4-4",
            Self::PhysiologicalSigh => "Suspiro Fisiológico (Huberman)",
            Self::Method478 => "Método Parasimpático 4-7-8",
        }
    }

    #[must_use]
    pub const fn inhale_seconds(self) -> u32 {
        match self {
            Self::Box4444 | Self::Method478 => 4,
            Self::PhysiologicalSigh => 3,
        }
    }

    #[must_use]
    pub const fn hold_seconds(self) -> u32 {
        match self {
            Self::Box4444 => 4,
            Self::PhysiologicalSigh => 1,
            Self::Method478 => 7,
        }
    }

    #[must_use]
    pub const fn exhale_seconds(self) -> u32 {
        match self {
            Self::Box4444 => 4,
            Self::PhysiologicalSigh => 6,
            Self::Method478 => 8,
        }
    }

    #[must_use]
    pub const fn hold_empty_seconds(self) -> u32 {
        match self {
            Self::Box4444 => 4,
            Self::PhysiologicalSigh | Self::Method478 => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreathingPhase {
    Inhale,
    Hold,
    Exhale,
    HoldEmpty,
}

impl BreathingPhase {
    #[must_use]
    pub const fn label_es(self) -> &'static str {
        match self {
            Self::Inhale => "INHALA PROFUNDO",
            Self::Hold => "MANTÉN",
            Self::Exhale => "EXHALA LENTO",
            Self::HoldEmpty => "PAUSA VACÍA",
        }
    }

    #[must_use]
    pub const fn frequency_hz(self) -> f32 {
        match self {
            Self::Inhale => 528.0,
            Self::Hold => 432.0,
            Self::Exhale => 396.0,
            Self::HoldEmpty => 352.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreathingState {
    pub protocol: BreathingProtocol,
    pub phase: BreathingPhase,
    pub phase_seconds_left: u32,
    pub total_seconds_left: u32,
    pub round: u32,
}

/// Detects the breathing protocol from a habit title.
#[must_use]
pub fn detect_protocol(habit_title: &str) -> BreathingProtocol {
    let norm = normalize_search_text(habit_title);
    if norm.contains("4-7-8") {
        BreathingProtocol::Method478
    } else if norm.contains("suspiro") || norm.contains("fisiol") {
        BreathingProtocol::PhysiologicalSigh
    } else {
        BreathingProtocol::Box4444
    }
}

/// Creates the initial breathing state for a protocol and total duration in seconds.
#[must_use]
pub fn initial_breathing_state(protocol: BreathingProtocol, total_seconds: u32) -> BreathingState {
    BreathingState {
        protocol,
        phase: BreathingPhase::Inhale,
        phase_seconds_left: protocol.inhale_seconds(),
        total_seconds_left: total_seconds,
        round: 1,
    }
}

/// Advances the breathing state machine by 1 second, returning `(next_state, phase_changed)`.
#[must_use]
pub fn tick_breathing(state: BreathingState) -> (BreathingState, bool) {
    if state.total_seconds_left == 0 {
        return (state, false);
    }

    let total_seconds_left = state.total_seconds_left.saturating_sub(1);
    if state.phase_seconds_left > 1 {
        return (
            BreathingState {
                phase_seconds_left: state.phase_seconds_left - 1,
                total_seconds_left,
                ..state
            },
            false,
        );
    }

    let (next_phase, next_phase_secs, next_round) = match state.phase {
        BreathingPhase::Inhale => (
            BreathingPhase::Hold,
            state.protocol.hold_seconds(),
            state.round,
        ),
        BreathingPhase::Hold => (
            BreathingPhase::Exhale,
            state.protocol.exhale_seconds(),
            state.round,
        ),
        BreathingPhase::Exhale => {
            let empty_secs = state.protocol.hold_empty_seconds();
            if empty_secs > 0 {
                (BreathingPhase::HoldEmpty, empty_secs, state.round)
            } else {
                (
                    BreathingPhase::Inhale,
                    state.protocol.inhale_seconds(),
                    state.round + 1,
                )
            }
        }
        BreathingPhase::HoldEmpty => (
            BreathingPhase::Inhale,
            state.protocol.inhale_seconds(),
            state.round + 1,
        ),
    };

    (
        BreathingState {
            protocol: state.protocol,
            phase: next_phase,
            phase_seconds_left: next_phase_secs,
            total_seconds_left,
            round: next_round,
        },
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("Respiración 4-7-8 Nocturna", BreathingProtocol::Method478)]
    #[case("Suspiro Fisiológico (Huberman)", BreathingProtocol::PhysiologicalSigh)]
    #[case("Box Breathing Táctico", BreathingProtocol::Box4444)]
    fn detects_protocol_from_title(#[case] title: &str, #[case] expected: BreathingProtocol) {
        assert_eq!(detect_protocol(title), expected);
    }

    #[test]
    fn box_breathing_cycles_through_all_4_phases_and_increments_round() {
        let mut state = initial_breathing_state(BreathingProtocol::Box4444, 60);
        assert_eq!(state.phase, BreathingPhase::Inhale);
        assert_eq!(state.phase_seconds_left, 4);
        assert_eq!(state.round, 1);

        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::Hold);

        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::Exhale);

        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::HoldEmpty);

        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::Inhale);
        assert_eq!(state.round, 2);
        assert_eq!(state.total_seconds_left, 44);
    }

    #[test]
    fn physiological_sigh_skips_hold_empty_and_increments_round() {
        let mut state = initial_breathing_state(BreathingProtocol::PhysiologicalSigh, 30);
        for _ in 0..10 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::Inhale);
        assert_eq!(state.round, 2);
    }
}
