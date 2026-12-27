use crate::dto::ProgramDto;
use crate::sla::normalize_search_text;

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
    serde_json::from_str(DEFAULT_PROGRAMS_JSON).unwrap_or_default()
}

/// Filters programs by category filter pill and accent-insensitive deep search across title, description, category, and items.
#[must_use]
pub fn filter_programs(programs: &[ProgramDto], category: &str, query: &str) -> Vec<ProgramDto> {
    let cat_norm = normalize_search_text(category);
    let q_norm = normalize_search_text(query);

    programs
        .iter()
        .filter(|prog| {
            if cat_norm == "all" || cat_norm.is_empty() {
                return true;
            }
            let p_cat = normalize_search_text(&prog.category);
            let p_title = normalize_search_text(&prog.title);
            let p_desc = normalize_search_text(&prog.description);
            p_cat.contains(&cat_norm) || p_title.contains(&cat_norm) || p_desc.contains(&cat_norm)
        })
        .filter(|prog| {
            if q_norm.is_empty() {
                return true;
            }
            normalize_search_text(&prog.title).contains(&q_norm)
                || normalize_search_text(&prog.description).contains(&q_norm)
                || normalize_search_text(&prog.category).contains(&q_norm)
                || prog.items.iter().any(|item| {
                    normalize_search_text(&item.title).contains(&q_norm)
                        || normalize_search_text(&item.description).contains(&q_norm)
                })
        })
        .cloned()
        .collect()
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
        assert_ne!(results.len(), 0);

        let anki_results = filter_programs(&programs, "Idiomas", "ingles");
        assert_eq!(anki_results.len(), 1);
    }
}
