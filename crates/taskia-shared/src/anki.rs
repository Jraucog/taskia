use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnkiFlashcard {
    pub id: u32,
    pub front: String,
    pub ipa: Option<String>,
    pub part_of_speech: String,
    pub back: String,
    pub context_sentence: String,
    pub sentence_translation: String,
    pub tip: Option<String>,
    pub category: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrsRating {
    Again, // 1: <1 min (requeue)
    Hard,  // 2: 1 day
    Good,  // 3: 3 days
    Easy,  // 4: 5 days
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnkiSessionState {
    pub queue: Vec<AnkiFlashcard>,
    pub current_index: usize,
    pub reviewed_count: usize,
    pub current_streak: usize,
    pub best_streak: usize,
}

pub const ANKI_CATEGORIES: [&str; 5] = [
    "All",
    "Business & Tech",
    "Phrasal Verbs",
    "Power Idioms",
    "Everyday Fluency",
];

/// Returns the 20 built-in tactical English flashcards.
#[must_use]
pub fn default_anki_deck() -> Vec<AnkiFlashcard> {
    todo!("implement default_anki_deck")
}

/// Filters flashcards by category and accent-insensitive query.
#[must_use]
pub fn filter_anki_deck(
    _deck: &[AnkiFlashcard],
    _category: &str,
    _query: &str,
) -> Vec<AnkiFlashcard> {
    todo!("implement filter_anki_deck")
}

/// Applies an SRS rating to the current card, returning a new immutable session state.
#[must_use]
pub fn rate_current_card(_state: &AnkiSessionState, _rating: SrsRating) -> AnkiSessionState {
    todo!("implement rate_current_card")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_deck_has_20_cards_across_4_categories() {
        let deck = default_anki_deck();
        assert_eq!(deck.len(), 20);
        assert_eq!(filter_anki_deck(&deck, "Business & Tech", "").len(), 6);
        assert_eq!(filter_anki_deck(&deck, "Phrasal Verbs", "").len(), 5);
        assert_eq!(filter_anki_deck(&deck, "Power Idioms", "").len(), 4);
        assert_eq!(filter_anki_deck(&deck, "Everyday Fluency", "").len(), 5);
    }

    #[test]
    fn accent_insensitive_search_matches_spanish_translations() {
        let deck = default_anki_deck();
        let hits = filter_anki_deck(&deck, "All", "repeticion espaciada");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].front, "Crucial");
    }

    #[test]
    fn srs_again_requeues_card_and_resets_streak_while_good_increments_streak() {
        let deck = default_anki_deck();
        let initial = AnkiSessionState {
            queue: deck[..2].to_vec(),
            current_index: 0,
            reviewed_count: 0,
            current_streak: 0,
            best_streak: 0,
        };
        let after_good = rate_current_card(&initial, SrsRating::Good);
        assert_eq!(after_good.reviewed_count, 1);
        assert_eq!(after_good.current_streak, 1);
        assert_eq!(after_good.best_streak, 1);
        assert_eq!(after_good.current_index, 1);

        let after_again = rate_current_card(&after_good, SrsRating::Again);
        assert_eq!(after_again.current_streak, 0);
        assert_eq!(after_again.best_streak, 1);
        assert_eq!(after_again.queue.len(), 3);
    }
}
