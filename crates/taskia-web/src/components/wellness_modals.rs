use leptos::prelude::*;
use taskia_shared::anki::{
    ANKI_CATEGORIES, AnkiSessionState, SrsRating, default_anki_deck, filter_anki_deck,
    rate_current_card,
};
use taskia_shared::breathing::{
    BreathingPhase, BreathingProtocol, detect_protocol, initial_breathing_state, tick_breathing,
};
use taskia_shared::dto::HabitDto;
use taskia_shared::skill_tree::calculate_skill_tree;
use taskia_shared::sla::clean_habit_title;

use crate::audio::{self, SoundscapePreset};
use crate::state::{ActiveModal, AppStore};

/// Tactical Breathing Trainer with dynamic orb, 3 protocols, and 528Hz/432Hz/396Hz/352Hz chimes.
#[component]
pub fn BreathingModal(habit: Option<HabitDto>) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let detected = habit
        .as_ref()
        .map_or(BreathingProtocol::PhysiologicalSigh, |h| {
            detect_protocol(&h.title)
        });
    let total_secs = habit.as_ref().map_or(180u32, |h| {
        if h.unit.to_ascii_lowercase().contains("min") {
            (h.target_value.max(1.0) as u32) * 60
        } else {
            (h.estimated_minutes.max(1) as u32) * 60
        }
    });

    let protocol = RwSignal::new(detected);
    let state = RwSignal::new(initial_breathing_state(detected, total_secs));
    let running = RwSignal::new(true);
    let habit_id = habit.as_ref().map(|h| h.id);

    // 1-second timer loop while modal is mounted
    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));

    wasm_bindgen_futures::spawn_local(async move {
        audio::play_tone(528.0, None, 1.1, 0.08, false);
        while alive.get_untracked() {
            gloo_timers::future::TimeoutFuture::new(1000).await;
            if !alive.get_untracked() || !running.get_untracked() {
                continue;
            }
            let current = state.get_untracked();
            if current.total_seconds_left == 0 {
                running.set(false);
                audio::play_zen_completion_chord();
                if let Some(hid) = habit_id {
                    store.toggle_habit_optimistic(hid, None);
                }
                break;
            }
            let (next, changed) = tick_breathing(current);
            state.set(next);
            if changed {
                audio::play_tone(next.phase.frequency_hz(), None, 1.1, 0.08, false);
            }
        }
    });

    let switch_protocol = move |p: BreathingProtocol| {
        protocol.set(p);
        state.set(initial_breathing_state(p, total_secs));
        running.set(true);
        audio::play_tone(528.0, None, 1.0, 0.08, false);
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/90 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card rounded-3xl p-6 space-y-5 text-center animate-fade-in">
                <div class="flex items-center justify-between">
                    <span class="theme-badge px-2.5 py-1 rounded-full text-[10px] font-bold">
                        {move || protocol.get().label_es()}
                    </span>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="flex gap-1.5 justify-center">
                    {[
                        (BreathingProtocol::Box4444, "Box 4-4-4-4"),
                        (BreathingProtocol::PhysiologicalSigh, "Suspiro"),
                        (BreathingProtocol::Method478, "4-7-8"),
                    ].into_iter().map(|(p, lbl)| view! {
                        <button
                            type="button"
                            class=move || if protocol.get() == p {
                                "px-2.5 py-1 rounded-lg theme-btn-primary text-[11px] font-bold"
                            } else {
                                "px-2.5 py-1 rounded-lg bg-slate-900 border border-slate-800 text-[11px] text-slate-400"
                            }
                            on:click=move |_| switch_protocol(p)
                        >
                            {lbl}
                        </button>
                    }).collect_view()}
                </div>

                // Dynamic Orb
                <div class="py-6 flex flex-col items-center justify-center">
                    <div class=move || {
                        let base = "w-40 h-40 rounded-full flex flex-col items-center justify-center transition-all duration-1000 border-2 shadow-2xl";
                        match state.get().phase {
                            BreathingPhase::Inhale => format!("{base} scale-110 bg-indigo-500/25 border-indigo-400 text-indigo-200"),
                            BreathingPhase::Hold => format!("{base} scale-110 bg-amber-500/25 border-amber-400 text-amber-200"),
                            BreathingPhase::Exhale => format!("{base} scale-90 bg-emerald-500/25 border-emerald-400 text-emerald-200"),
                            BreathingPhase::HoldEmpty => format!("{base} scale-85 bg-slate-800/60 border-slate-500 text-slate-300"),
                        }
                    }>
                        <span class="text-xs font-black tracking-wider">{move || state.get().phase.label_es()}</span>
                        <span class="text-4xl font-black tabular-nums mt-1">{move || state.get().phase_seconds_left}</span>
                        <span class="text-[10px] opacity-75">{move || format!("{:.0} Hz", state.get().phase.frequency_hz())}</span>
                    </div>
                </div>

                <div class="flex justify-center gap-6 text-xs text-slate-400 tabular-nums">
                    <span>{move || format!("Ronda #{}", state.get().round)}</span>
                    <span>{move || {
                        let rem = state.get().total_seconds_left;
                        format!("Restante: {:02}:{:02}", rem / 60, rem % 60)
                    }}</span>
                </div>

                <div class="flex gap-2">
                    <button
                        type="button"
                        class="flex-1 py-2.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-200"
                        on:click=move |_| running.update(|r| *r = !*r)
                    >
                        {move || if running.get() { "⏸️ Pausar" } else { "▶️ Continuar" }}
                    </button>
                    <button
                        type="button"
                        class="flex-1 py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                        on:click=move |_| {
                            if let Some(hid) = habit_id {
                                store.toggle_habit_optimistic(hid, None);
                            }
                            audio::play_zen_completion_chord();
                            store.active_modal.set(ActiveModal::None);
                        }
                    >
                        "✅ Listo"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Interactive Anki SRS Flashcard Modal with 20 cards, TTS, Shadowing, and 528Hz ambient sound.
#[component]
pub fn AnkiInteractiveModal(habit: Option<HabitDto>) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let full_deck = default_anki_deck();
    let category = RwSignal::new("All".to_owned());
    let search = RwSignal::new(String::new());
    let flipped = RwSignal::new(false);
    let shadowing = RwSignal::new(true);
    let ambient_on = RwSignal::new(false);

    let session = RwSignal::new(AnkiSessionState {
        queue: full_deck.clone(),
        current_index: 0,
        reviewed_count: 0,
        current_streak: 0,
        best_streak: 0,
    });

    on_cleanup(audio::stop_ambient);

    let rebuild_deck = move |cat: String, q: String| {
        let filtered = filter_anki_deck(&full_deck, &cat, &q);
        session.set(AnkiSessionState {
            queue: filtered,
            current_index: 0,
            reviewed_count: 0,
            current_streak: 0,
            best_streak: 0,
        });
        flipped.set(false);
    };
    let rebuild_cat = rebuild_deck.clone();
    let rebuild_q = rebuild_deck;

    let rate = move |r: SrsRating| {
        let next = rate_current_card(&session.get_untracked(), r);
        session.set(next);
        flipped.set(false);
        audio::vibrate_ms(14);
    };

    let habit_id = habit.as_ref().map(|h| h.id);

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/85 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card anki-modal-card rounded-3xl p-5 space-y-4 max-h-[92vh] overflow-y-auto animate-fade-in">
                <div class="flex items-center justify-between gap-2">
                    <div>
                        <h3 class="text-base font-black text-white">"🇬🇧 Anki SRS — Inglés Táctico"</h3>
                        <p class="text-[11px] text-slate-400 tabular-nums">
                            {move || {
                                let s = session.get();
                                format!("Revisadas: {} • Racha: {} (Mejor: {})", s.reviewed_count, s.current_streak, s.best_streak)
                            }}
                        </p>
                    </div>
                    <div class="flex gap-1.5">
                        <button
                            type="button"
                            class=move || if ambient_on.get() {
                                "px-2.5 py-1.5 rounded-xl bg-emerald-600 text-white text-xs font-bold"
                            } else {
                                "px-2.5 py-1.5 rounded-xl bg-slate-800 text-slate-300 text-xs font-bold"
                            }
                            on:click=move |_| {
                                let next = !ambient_on.get_untracked();
                                ambient_on.set(next);
                                if next { audio::start_ambient(SoundscapePreset::Freq528Hz); } else { audio::stop_ambient(); }
                            }
                        >
                            "🎵 528Hz"
                        </button>
                        <button
                            type="button"
                            class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                            on:click=move |_| {
                                audio::stop_ambient();
                                store.active_modal.set(ActiveModal::None);
                            }
                        >
                            "✕"
                        </button>
                    </div>
                </div>

                <div class="flex gap-2">
                    <input
                        type="search"
                        placeholder="Buscar palabra o traducción (sin tildes)..."
                        class="flex-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                        prop:value=move || search.get()
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            search.set(val.clone());
                            rebuild_q(category.get_untracked(), val);
                        }
                    />
                    <button
                        type="button"
                        class=move || if shadowing.get() {
                            "px-3 py-2 rounded-xl bg-indigo-950 border border-indigo-600 text-indigo-300 text-xs font-bold"
                        } else {
                            "px-3 py-2 rounded-xl bg-slate-900 border border-slate-800 text-slate-400 text-xs font-bold"
                        }
                        on:click=move |_| shadowing.update(|v| *v = !*v)
                    >
                        "🗣️ Shadow"
                    </button>
                </div>

                <div class="flex gap-1.5 overflow-x-auto pb-1">
                    {ANKI_CATEGORIES.into_iter().map(|cat| {
                        let rb = rebuild_cat.clone();
                        view! {
                            <button
                                type="button"
                                class=move || if category.get() == cat {
                                    "shrink-0 px-2.5 py-1 rounded-full theme-btn-primary text-[11px] font-bold"
                                } else {
                                    "shrink-0 px-2.5 py-1 rounded-full bg-slate-900 border border-slate-800 text-[11px] text-slate-400"
                                }
                                on:click=move |_| {
                                    category.set(cat.to_owned());
                                    rb(cat.to_owned(), search.get_untracked());
                                }
                            >
                                {cat}
                            </button>
                        }
                    }).collect_view()}
                </div>

                {move || {
                    let s = session.get();
                    if let Some(card) = s.queue.get(s.current_index).cloned() {
                        let front_tts = card.front.clone();
                        let ctx_tts = card.context_sentence.clone();
                        let front_tap = card.front.clone();
                        view! {
                            <div class="space-y-4">
                                <div
                                    class="rounded-3xl bg-slate-950/80 border border-slate-700/80 p-6 min-h-56 flex flex-col justify-between cursor-pointer space-y-4"
                                    on:click=move |_| {
                                        if shadowing.get_untracked() && !flipped.get_untracked() {
                                            audio::speak_english(&front_tap);
                                        }
                                        flipped.update(|f| *f = !*f);
                                    }
                                >
                                    <div class="flex items-center justify-between text-[11px] text-slate-400">
                                        <span class="theme-badge px-2 py-0.5 rounded-full font-bold">{card.category.clone()}</span>
                                        <span class="tabular-nums">{format!("{}/{}", s.current_index + 1, s.queue.len())}</span>
                                    </div>

                                    <div class="text-center space-y-2 py-2">
                                        <p class="text-2xl font-black text-white">{card.front.clone()}</p>
                                        {card.ipa.clone().map(|ipa| view! {
                                            <p class="text-xs font-mono text-indigo-300">{format!("{ipa} • {}", card.part_of_speech)}</p>
                                        })}
                                        <button
                                            type="button"
                                            class="mt-2 px-3 py-1 rounded-lg bg-slate-800 text-xs text-slate-200 font-bold"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                audio::speak_english(&front_tts);
                                            }
                                        >
                                            "🔊 Pronunciar"
                                        </button>
                                    </div>

                                    {if flipped.get() {
                                        view! {
                                            <div class="pt-3 border-t border-slate-800 space-y-2 text-left text-xs animate-fade-in">
                                                <p class="text-sm font-extrabold text-emerald-400">{card.back.clone()}</p>
                                                <div class="rounded-xl bg-slate-900/80 p-3 space-y-1">
                                                    <div class="flex items-center justify-between gap-2">
                                                        <p class="text-slate-200 font-semibold">{card.context_sentence.clone()}</p>
                                                        <button
                                                            type="button"
                                                            class="px-2 py-1 rounded bg-slate-800 text-[11px] shrink-0"
                                                            on:click=move |ev| {
                                                                ev.stop_propagation();
                                                                audio::speak_english(&ctx_tts);
                                                            }
                                                        >
                                                            "🔊"
                                                        </button>
                                                    </div>
                                                    <p class="text-slate-400 italic">{card.sentence_translation.clone()}</p>
                                                </div>
                                                {card.tip.clone().map(|tip| view! {
                                                    <p class="text-[11px] text-amber-300">{format!("💡 {tip}")}</p>
                                                })}
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="text-center text-xs text-slate-500">"Toca la tarjeta para revelar significado y ejemplo"</p>
                                        }.into_any()
                                    }}
                                </div>

                                <div class="grid grid-cols-4 gap-2">
                                    <button type="button" class="py-2.5 rounded-xl bg-red-950/70 border border-red-700/60 text-red-300 text-xs font-bold" on:click=move |_| rate(SrsRating::Again)>"1 Repetir"</button>
                                    <button type="button" class="py-2.5 rounded-xl bg-amber-950/70 border border-amber-700/60 text-amber-300 text-xs font-bold" on:click=move |_| rate(SrsRating::Hard)>"2 Difícil"</button>
                                    <button type="button" class="py-2.5 rounded-xl bg-emerald-950/70 border border-emerald-700/60 text-emerald-300 text-xs font-bold" on:click=move |_| rate(SrsRating::Good)>"3 Bien"</button>
                                    <button type="button" class="py-2.5 rounded-xl bg-indigo-950/70 border border-indigo-700/60 text-indigo-300 text-xs font-bold" on:click=move |_| rate(SrsRating::Easy)>"4 Fácil"</button>
                                </div>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="rounded-3xl bg-emerald-950/40 border border-emerald-700/50 p-6 text-center space-y-3">
                                <div class="text-3xl">"🎉"</div>
                                <h4 class="font-black text-white">"¡Sesión Anki Completada!"</h4>
                                <p class="text-xs text-slate-300">
                                    {format!("Revisaste {} tarjetas (Mejor racha: {}).", s.reviewed_count, s.best_streak)}
                                </p>
                                <button
                                    type="button"
                                    class="px-5 py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                                    on:click=move |_| {
                                        if let Some(hid) = habit_id {
                                            store.toggle_habit_optimistic(hid, Some(s.reviewed_count.max(1) as f64));
                                        }
                                        audio::stop_ambient();
                                        audio::play_celebration_chime();
                                        store.active_modal.set(ActiveModal::None);
                                    }
                                >
                                    "✅ Registrar Progreso"
                                </button>
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

/// 9-Level RPG Skill Tree Modal.
#[component]
pub fn SkillTreeModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let sla = store
        .metrics
        .get_untracked()
        .map_or(85.0, |m| m.habits_meeting_sla_percent);
    let profile = calculate_skill_tree(
        &store.habits.get_untracked(),
        store.streak.get_untracked().current,
        sla,
    );
    let pillars = [
        (
            "💪 Fuerza & Vitalidad",
            profile.pillars.physical_xp,
            profile.pillars.physical_percent,
            "bg-emerald-500",
        ),
        (
            "🧠 Cognición & Foco Profundo",
            profile.pillars.cognitive_xp,
            profile.pillars.cognitive_percent,
            "bg-indigo-500",
        ),
        (
            "🧘 Zen & Calma Vagal",
            profile.pillars.zen_xp,
            profile.pillars.zen_percent,
            "bg-teal-400",
        ),
        (
            "🛡️ Disciplina & Voluntad",
            profile.pillars.discipline_xp,
            profile.pillars.discipline_percent,
            "bg-amber-400",
        ),
    ];

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/85 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card mastery-modal-card rounded-3xl p-6 space-y-5 animate-fade-in">
                <div class="flex items-start justify-between">
                    <div>
                        <span class="theme-badge px-2.5 py-0.5 rounded-full text-[10px] font-black">
                            {format!("NIVEL {} / 9", profile.level)}
                        </span>
                        <h3 class="text-xl font-black text-white mt-1">{profile.rank_title}</h3>
                        <p class="text-xs text-slate-400 tabular-nums">
                            {format!("{} XP • Siguiente rango: {}", profile.total_xp, profile.next_rank_title)}
                        </p>
                    </div>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="space-y-1">
                    <div class="flex justify-between text-xs tabular-nums">
                        <span class="text-slate-400">"Progreso de Nivel"</span>
                        <span class="font-bold text-indigo-300">{format!("{}%", profile.progress_percent)}</span>
                    </div>
                    <div class="h-3 rounded-full bg-slate-800 overflow-hidden">
                        <div class="h-full theme-progress-bar rounded-full" style=format!("width: {}%", profile.progress_percent) />
                    </div>
                </div>

                <div class="space-y-3">
                    {pillars.into_iter().map(|(lbl, xp, pct, bar_cls)| view! {
                        <div class="space-y-1">
                            <div class="flex justify-between text-xs">
                                <span class="font-bold text-slate-200">{lbl}</span>
                                <span class="text-slate-400 tabular-nums">{format!("{xp} XP ({pct}%)")}</span>
                            </div>
                            <div class="h-2 rounded-full bg-slate-800 overflow-hidden">
                                <div class=format!("h-full rounded-full {bar_cls}") style=format!("width: {pct}%") />
                            </div>
                        </div>
                    }).collect_view()}
                </div>

                <button
                    type="button"
                    class="w-full py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                    on:click=move |_| store.active_modal.set(ActiveModal::ShareSnapshot)
                >
                    "📸 Compartir Tarjeta Mastery"
                </button>
            </div>
        </div>
    }
}

/// Tactical Focus Session Modal with live stopwatch, task queue, and 5 offline ambient soundscapes.
#[component]
pub fn TacticalFocusSessionModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let all = store.habits.get_untracked();
    let pending: Vec<HabitDto> = all
        .iter()
        .filter(|h| !h.today_log.as_ref().is_some_and(|l| l.completed))
        .cloned()
        .collect();
    let queue = RwSignal::new(if pending.is_empty() { all } else { pending });
    let idx = RwSignal::new(0usize);
    let elapsed_secs = RwSignal::new(0u32);
    let running = RwSignal::new(true);
    let sound_preset = RwSignal::new(SoundscapePreset::Freq528Hz);
    let sound_on = RwSignal::new(false);

    let alive = RwSignal::new(true);
    on_cleanup(move || {
        alive.set(false);
        audio::stop_ambient();
    });

    wasm_bindgen_futures::spawn_local(async move {
        while alive.get_untracked() {
            gloo_timers::future::TimeoutFuture::new(1000).await;
            if alive.get_untracked() && running.get_untracked() {
                elapsed_secs.update(|s| *s += 1);
            }
        }
    });

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/90 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card tactical-focus-modal-card rounded-3xl p-6 space-y-5 text-center animate-fade-in">
                <div class="flex items-center justify-between">
                    <span class="theme-badge px-2.5 py-1 rounded-full text-[10px] font-black">"🎯 SESIÓN DE ENFOQUE TÁCTICO"</span>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| {
                            audio::stop_ambient();
                            store.active_modal.set(ActiveModal::None);
                        }
                    >
                        "✕"
                    </button>
                </div>

                {move || {
                    let q = queue.get();
                    let cur = q.get(idx.get() % q.len().max(1)).cloned();
                    match cur {
                        Some(h) => {
                            let hid = h.id;
                            let clean = clean_habit_title(&h.title).to_owned();
                            view! {
                                <div class="space-y-4">
                                    <div>
                                        <h3 class="text-lg font-black text-white">{clean}</h3>
                                        <p class="text-xs text-slate-400 mt-1">{h.description.clone()}</p>
                                    </div>
                                    <div class="text-5xl font-black tabular-nums text-emerald-400 py-2">
                                        {move || {
                                            let s = elapsed_secs.get();
                                            format!("{:02}:{:02}", s / 60, s % 60)
                                        }}
                                    </div>
                                    <div class="flex justify-center gap-2">
                                        <button
                                            type="button"
                                            class="px-3 py-1.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-200"
                                            on:click=move |_| running.update(|r| *r = !*r)
                                        >
                                            {move || if running.get() { "⏸️ Pausar" } else { "▶️ Reanudar" }}
                                        </button>
                                        <button
                                            type="button"
                                            class="px-3 py-1.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-200"
                                            on:click=move |_| elapsed_secs.set(0)
                                        >
                                            "↺ Reiniciar"
                                        </button>
                                    </div>

                                    // Soundscape bar
                                    <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3 flex items-center justify-between gap-2">
                                        <button
                                            type="button"
                                            class="text-xs font-bold text-indigo-300"
                                            on:click=move |_| {
                                                let next = sound_preset.get_untracked().next_focus_preset();
                                                sound_preset.set(next);
                                                if sound_on.get_untracked() {
                                                    audio::start_ambient(next);
                                                }
                                            }
                                        >
                                            {move || format!("🎧 {}", sound_preset.get().label())}
                                        </button>
                                        <button
                                            type="button"
                                            class=move || if sound_on.get() {
                                                "px-3 py-1.5 rounded-lg bg-emerald-600 text-white text-xs font-bold"
                                            } else {
                                                "px-3 py-1.5 rounded-lg bg-slate-800 text-slate-300 text-xs font-bold"
                                            }
                                            on:click=move |_| {
                                                let next = !sound_on.get_untracked();
                                                sound_on.set(next);
                                                if next {
                                                    audio::start_ambient(sound_preset.get_untracked());
                                                } else {
                                                    audio::stop_ambient();
                                                }
                                            }
                                        >
                                            {move || if sound_on.get() { "Silenciar" } else { "Activar Audio" }}
                                        </button>
                                    </div>

                                    <div class="flex gap-2">
                                        <button
                                            type="button"
                                            class="flex-1 py-2.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-300"
                                            on:click=move |_| {
                                                idx.update(|i| *i += 1);
                                                elapsed_secs.set(0);
                                            }
                                        >
                                            "⏭️ Saltar"
                                        </button>
                                        <button
                                            type="button"
                                            class="flex-1 py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                                            on:click=move |_| {
                                                store.toggle_habit_optimistic(hid, None);
                                                idx.update(|i| *i += 1);
                                                elapsed_secs.set(0);
                                            }
                                        >
                                            "✅ ¡Tarea Cumplida!"
                                        </button>
                                    </div>
                                </div>
                            }.into_any()
                        }
                        None => view! {
                            <p class="text-xs text-slate-400">"Agrega hábitos para iniciar tu sesión de enfoque."</p>
                        }.into_any(),
                    }
                }}
            </div>
        </div>
    }
}
