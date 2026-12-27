use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreathingProtocol {
    Box4444,
    PhysiologicalSigh,
    Method478,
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
pub fn detect_protocol(_habit_title: &str) -> BreathingProtocol {
    todo!("implement detect_protocol")
}

/// Creates the initial breathing state for a protocol and total duration in seconds.
#[must_use]
pub fn initial_breathing_state(_protocol: BreathingProtocol, _total_seconds: u32) -> BreathingState {
    todo!("implement initial_breathing_state")
}

/// Advances the breathing state machine by 1 second, returning `(next_state, phase_changed)`.
#[must_use]
pub fn tick_breathing(_state: BreathingState) -> (BreathingState, bool) {
    todo!("implement tick_breathing")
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

        // 4 ticks -> Hold
        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::Hold);

        // 4 ticks -> Exhale
        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::Exhale);

        // 4 ticks -> HoldEmpty
        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::HoldEmpty);

        // 4 ticks -> Inhale, round 2
        for _ in 0..4 {
            let (next, _) = tick_breathing(state);
            state = next;
        }
        assert_eq!(state.phase, BreathingPhase::Inhale);
        assert_eq!(state.round, 2);
        assert_eq!(state.total_seconds_left, 44);
    }
}
