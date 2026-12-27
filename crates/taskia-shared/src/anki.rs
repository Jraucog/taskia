use serde::{Deserialize, Serialize};

use crate::sla::normalize_search_text;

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
    Again,
    Hard,
    Good,
    Easy,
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

#[allow(clippy::too_many_arguments)]
fn card(
    id: u32,
    front: &str,
    ipa: &str,
    pos: &str,
    back: &str,
    sentence: &str,
    translation: &str,
    tip: &str,
    category: &str,
) -> AnkiFlashcard {
    AnkiFlashcard {
        id,
        front: front.to_owned(),
        ipa: Some(ipa.to_owned()),
        part_of_speech: pos.to_owned(),
        back: back.to_owned(),
        context_sentence: sentence.to_owned(),
        sentence_translation: translation.to_owned(),
        tip: Some(tip.to_owned()),
        category: category.to_owned(),
    }
}

/// Returns the 20 built-in tactical English flashcards.
#[must_use]
pub fn default_anki_deck() -> Vec<AnkiFlashcard> {
    vec![
        card(
            1,
            "Leverage",
            "/ˈlev.ər.ɪdʒ/",
            "verb / noun",
            "Apalancar / Aprovechar al máximo un recurso",
            "We should leverage our automated pipeline to ship updates twice as fast.",
            "Deberíamos aprovechar nuestro flujo automatizado para lanzar actualizaciones el doble de rápido.",
            "Piensa en una palanca física (lever) que multiplica tu fuerza con menor esfuerzo.",
            "Business & Tech",
        ),
        card(
            2,
            "Bottleneck",
            "/ˈbɒt.əl.nek/",
            "noun",
            "Cuello de botella / Punto de bloqueo",
            "Slow code reviews became the main bottleneck in our two-week sprint.",
            "Las revisiones de código lentas se convirtieron en el principal cuello de botella en nuestro sprint de dos semanas.",
            "El cuello de una botella: la parte angosta que limita el flujo del líquido.",
            "Business & Tech",
        ),
        card(
            3,
            "Trade-off",
            "/ˈtreɪd.ɒf/",
            "noun",
            "Compromiso / Concesión mutua / Balance de costo vs beneficio",
            "Choosing a local-first SQLite database was a trade-off between simplicity and real-time syncing.",
            "Elegir una base de datos SQLite local-first fue un balance entre simplicidad y sincronización en tiempo real.",
            "Cuando 'comercias' (trade) una ventaja por otra para tomar una decisión pragmática.",
            "Business & Tech",
        ),
        card(
            4,
            "Streamline",
            "/ˈstriːm.laɪn/",
            "verb",
            "Optimizar / Simplificar y hacer más eficiente un proceso",
            "We streamlined our onboarding flow, reducing churn by 35% on day one.",
            "Optimizamos nuestro flujo de incorporación, reduciendo el abandono un 35% el primer día.",
            "Dar forma aerodinámica a algo para que fluya sin resistencia.",
            "Business & Tech",
        ),
        card(
            5,
            "Scalability",
            "/ˌskeɪ.ləˈbɪl.ə.ti/",
            "noun",
            "Escalabilidad / Capacidad de crecer sostenidamente",
            "Building modular components guarantees scalability as the user base expands.",
            "Construir componentes modulares garantiza escalabilidad a medida que la base de usuarios crece.",
            "Escala (scale) + habilidad (ability).",
            "Business & Tech",
        ),
        card(
            6,
            "Runway",
            "/ˈrʌn.weɪ/",
            "noun",
            "Pista de despegue / Meses de caja financiera restantes",
            "With current revenue and expenses, the company has 18 months of runway.",
            "Con los ingresos y gastos actuales, la empresa tiene 18 meses de pista financiera.",
            "La pista de un aeropuerto antes de que el avión tenga que despegar o estrellarse.",
            "Business & Tech",
        ),
        card(
            7,
            "Figure out",
            "/ˈfɪɡ.ər aʊt/",
            "phrasal verb",
            "Descifrar / Encontrar la solución a un problema",
            "Give me twenty minutes and I'll figure out what is causing that latency spike.",
            "Dame veinte minutos y descifraré qué está causando ese pico de latencia.",
            "Muy usado en el día a día para 'resolver' o 'entender'.",
            "Phrasal Verbs",
        ),
        card(
            8,
            "Call off",
            "/kɔːl ɒf/",
            "phrasal verb",
            "Cancelar (una reunión, plan o evento)",
            "They had to call off the sync meeting because the team leads were offline.",
            "Tuvieron que cancelar la reunión de sincronización porque los líderes de equipo estaban desconectados.",
            "Diferente de 'put off' (posponer). 'Call off' es cancelación definitiva.",
            "Phrasal Verbs",
        ),
        card(
            9,
            "Bring up",
            "/brɪŋ ʌp/",
            "phrasal verb",
            "Mencionar un tema / Sacar a relucir en una conversación",
            "Make sure to bring up the budget constraints during the quarterly review.",
            "Asegúrate de sacar a relucir las limitaciones de presupuesto durante la revisión trimestral.",
            "'Traer hacia arriba' el tema a la mesa de discusión.",
            "Phrasal Verbs",
        ),
        card(
            10,
            "Keep up with",
            "/kiːp ʌp wɪð/",
            "phrasal verb",
            "Mantenerse al ritmo de / Seguir el paso",
            "It is hard to keep up with every AI tool release without a strict habit routine.",
            "Es difícil mantenerse al ritmo de cada lanzamiento de herramientas de IA sin una rutina de hábitos estricta.",
            "Caminar al lado de alguien sin quedarte atrás.",
            "Phrasal Verbs",
        ),
        card(
            11,
            "Cut down on",
            "/kʌt daʊn ɒn/",
            "phrasal verb",
            "Reducir el consumo o frecuencia de algo",
            "I need to cut down on caffeine after 2:00 PM to improve my deep sleep score.",
            "Necesito reducir la cafeína después de las 2:00 PM para mejorar mi puntaje de sueño profundo.",
            "Cortar hacia abajo el volumen o cantidad.",
            "Phrasal Verbs",
        ),
        card(
            12,
            "Hit the nail on the head",
            "/hɪt ðə neɪl ɒn ðə hed/",
            "idiom",
            "Dar en el clavo / Acertar con precisión exacta",
            "Your diagnosis of the architecture issue hit the nail on the head.",
            "Tu diagnóstico sobre el problema de arquitectura dio exactamente en el clavo.",
            "Golpear con el martillo justo en la cabeza del clavo.",
            "Power Idioms",
        ),
        card(
            13,
            "Cut corners",
            "/kʌt ˈkɔː.nəz/",
            "idiom",
            "Tomar atajos dudosos / Abaratar sacrificando calidad",
            "Never cut corners on security auditing when deploying financial code.",
            "Nunca tomes atajos imprudentes en auditoría de seguridad al desplegar código financiero.",
            "Cortar esquinas para ir más rápido, arriesgando tropezar.",
            "Power Idioms",
        ),
        card(
            14,
            "On the same page",
            "/ɒn ðə seɪm peɪdʒ/",
            "idiom",
            "Estar alineados / Compartir el mismo entendimiento",
            "Let's review the product roadmap so that engineering and sales are on the same page.",
            "Revisemos la hoja de ruta del producto para que ingeniería y ventas estén en la misma página.",
            "Leyendo la misma página de un libro al mismo tiempo.",
            "Power Idioms",
        ),
        card(
            15,
            "Under the weather",
            "/ˈʌn.dər ðə ˈweð.ər/",
            "idiom",
            "Sentirse algo indispuesto o con malestar físico",
            "I am feeling a bit under the weather today, so I will work asynchronously from home.",
            "Me siento un poco indispuesto hoy, así que trabajaré de forma asíncrona desde casa.",
            "Sentirse afectado por el clima (cansancio, resfrío leve).",
            "Power Idioms",
        ),
        card(
            16,
            "Reliant",
            "/rɪˈlaɪ.ənt/",
            "adjective",
            "Dependiente de / Que confía en un soporte externo",
            "The application is self-contained and not reliant on third-party servers.",
            "La aplicación es autónoma y no depende de servidores de terceros.",
            "De la raíz 'rely on' (depender de).",
            "Everyday Fluency",
        ),
        card(
            17,
            "Consistent",
            "/kənˈsɪs.tənt/",
            "adjective",
            "Constante / Coherente / Disciplinado en el tiempo",
            "Consistent execution beats raw talent every single time.",
            "La ejecución constante supera al talento puro en todas las ocasiones.",
            "El pilar de los hábitos y el SLA.",
            "Everyday Fluency",
        ),
        card(
            18,
            "Overwhelmed",
            "/ˌoʊ.vɚˈwelmd/",
            "adjective",
            "Abrumado / Saturado mentalmente por exceso de tareas",
            "When you feel overwhelmed, switch to Shield Mode and finish just one 5-minute task.",
            "Cuando te sientas abrumado, activa el Modo Escudo y termina solo una tarea de 5 minutos.",
            "Una ola gigante que te cubre por completo (whelm).",
            "Everyday Fluency",
        ),
        card(
            19,
            "Crucial",
            "/ˈkruː.ʃəl/",
            "adjective",
            "Crucial / Decisivo / Fundamental",
            "Spaced repetition is crucial for moving words into long-term memory.",
            "La repetición espaciada es crucial para trasladar palabras a la memoria de largo plazo.",
            "Un cruce de caminos vital donde se decide el resultado.",
            "Everyday Fluency",
        ),
        card(
            20,
            "Seamless",
            "/ˈsiːm.ləs/",
            "adjective",
            "Fluido / Sin fisuras / Sin fricción apreciable",
            "The offline-to-online transition should be seamless for the user.",
            "La transición de offline a online debe ser fluida y sin fisuras para el usuario.",
            "Sin costuras (seam = costura de ropa).",
            "Everyday Fluency",
        ),
    ]
}

/// Filters flashcards by category and accent-insensitive query.
#[must_use]
pub fn filter_anki_deck(deck: &[AnkiFlashcard], category: &str, query: &str) -> Vec<AnkiFlashcard> {
    let norm_q = normalize_search_text(query);
    deck.iter()
        .filter(|card| category.eq_ignore_ascii_case("all") || card.category == category)
        .filter(|card| {
            if norm_q.is_empty() {
                return true;
            }
            normalize_search_text(&card.front).contains(&norm_q)
                || normalize_search_text(&card.back).contains(&norm_q)
                || normalize_search_text(&card.context_sentence).contains(&norm_q)
                || normalize_search_text(&card.sentence_translation).contains(&norm_q)
                || normalize_search_text(&card.category).contains(&norm_q)
        })
        .cloned()
        .collect()
}

/// Applies an SRS rating to the current card, returning a new immutable session state.
#[must_use]
pub fn rate_current_card(state: &AnkiSessionState, rating: SrsRating) -> AnkiSessionState {
    let mut next = state.clone();
    let Some(current_card) = next.queue.get(next.current_index).cloned() else {
        return next;
    };

    next.reviewed_count += 1;
    match rating {
        SrsRating::Again => {
            next.current_streak = 0;
            next.queue.push(current_card);
        }
        SrsRating::Hard => {
            next.current_streak = 0;
        }
        SrsRating::Good | SrsRating::Easy => {
            next.current_streak += 1;
            next.best_streak = next.best_streak.max(next.current_streak);
        }
    }
    next.current_index += 1;
    next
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
