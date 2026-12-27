use crate::dto::ProgramDto;

const DEFAULT_PROGRAMS_JSON: &str = include_str!("../data/default_programs.json");

pub const PROGRAM_CATEGORY_FILTERS: [&str; 12] = [
    "all",
    "Idiomas",
    "Respiración",
    "Fuerza",
    "Disciplina",
    "Software",
    "Sueño",
    "Nutrición",
    "Música",
    "Hogar",
    "Desarrollo",
    "Foco",
];

/// Loads all 13 built-in official Taskia programs from embedded JSON.
#[must_use]
pub fn default_programs() -> Vec<ProgramDto> {
    let _ = DEFAULT_PROGRAMS_JSON;
    todo!("implement default_programs")
}

/// Filters programs by category filter pill and accent-insensitive deep search across title, description, category, and items.
#[must_use]
pub fn filter_programs(
    _programs: &[ProgramDto],
    _category: &str,
    _query: &str,
) -> Vec<ProgramDto> {
    todo!("implement filter_programs")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_13_official_programs_including_impulse_and_anki() {
        let programs = default_programs();
        assert_eq!(programs.len(), 13);
        assert!(programs.iter().any(|p| p.title.contains("Impulse")));
        assert!(programs.iter().any(|p| p.title.contains("Anki")));
    }

    #[test]
    fn deep_search_is_accent_insensitive_and_searches_nested_items() {
        let programs = default_programs();
        let results = filter_programs(&programs, "all", "respiracion");
        assert!(!results.is_empty());

        let anki_results = filter_programs(&programs, "Idiomas", "ingles");
        assert_eq!(anki_results.len(), 1);
    }
}
