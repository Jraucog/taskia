use chrono::Utc;
use leptos::prelude::*;
use taskia_shared::anxiety::{
    ANSWER_OPTIONS_ES, ANXIETY_SYMPTOMS, ANXIETY_TRIGGERS, AssessmentKind, AssessmentResult,
    DailyAnxietyLog, ZEN_AFFIRMATIONS, ZenGameType, ZenSessionRecord, evaluate_assessment,
    questions_for,
};
use wasm_bindgen::JsCast;
use web_sys::CanvasRenderingContext2d;

use crate::audio;
use crate::state::{ActiveModal, AppStore, today_iso};

/// Clinical GAD-7 (7 Qs) & Mental Burnout (5 Qs) Assessment Modal.
#[component]
pub fn AnxietyAssessmentModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let kind = RwSignal::new(AssessmentKind::AnxietyGad7);
    let q_idx = RwSignal::new(0usize);
    let answers = RwSignal::new(Vec::<u8>::new());
    let final_result = RwSignal::new(Option::<AssessmentResult>::None);

    let reset_kind = move |next: AssessmentKind| {
        kind.set(next);
        q_idx.set(0);
        answers.set(Vec::new());
        final_result.set(None);
    };

    let choose = move |score: u8| {
        audio::play_bubble_chime(usize::from(score) + 1);
        audio::vibrate_ms(14);
        let mut ans = answers.get_untracked();
        let idx = q_idx.get_untracked();
        if idx < ans.len() {
            ans[idx] = score;
        } else {
            ans.push(score);
        }
        answers.set(ans.clone());
        let total = questions_for(kind.get_untracked()).len();
        if idx + 1 >= total {
            let res = evaluate_assessment(
                kind.get_untracked(),
                &ans,
                &today_iso(),
                &format!("assess-{}", Utc::now().timestamp_millis()),
            );
            store.record_assessment(res.clone());
            final_result.set(Some(res));
            audio::play_zen_completion_chord();
        } else {
            q_idx.set(idx + 1);
        }
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/85 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card anxiety-modal-card rounded-3xl p-5 space-y-4 max-h-[90vh] overflow-y-auto animate-fade-in">
                <div class="flex items-center justify-between">
                    <h3 class="text-base font-black text-white">"🩺 Evaluación Clínica de Ansiedad"</h3>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="grid grid-cols-2 gap-2">
                    <button
                        type="button"
                        class=move || if kind.get() == AssessmentKind::AnxietyGad7 {
                            "py-2 rounded-xl theme-btn-primary text-xs font-bold"
                        } else {
                            "py-2 rounded-xl bg-slate-900 border border-slate-800 text-xs text-slate-400"
                        }
                        on:click=move |_| reset_kind(AssessmentKind::AnxietyGad7)
                    >
                        "Ansiedad GAD-7 (7)"
                    </button>
                    <button
                        type="button"
                        class=move || if kind.get() == AssessmentKind::MentalBurnout {
                            "py-2 rounded-xl theme-btn-primary text-xs font-bold"
                        } else {
                            "py-2 rounded-xl bg-slate-900 border border-slate-800 text-xs text-slate-400"
                        }
                        on:click=move |_| reset_kind(AssessmentKind::MentalBurnout)
                    >
                        "Fatiga & Burnout (5)"
                    </button>
                </div>

                {move || {
                    if let Some(res) = final_result.get() {
                        view! {
                            <div class="space-y-4 animate-fade-in">
                                <div class="rounded-2xl bg-slate-950/70 border border-teal-700/40 p-4 text-center space-y-1">
                                    <p class="text-xs text-slate-400">"Severidad Evaluada"</p>
                                    <p class="text-2xl font-black text-teal-300">{res.severity.label_es()}</p>
                                    <p class="text-xs text-slate-300 tabular-nums">
                                        {format!("Puntaje: {}/{} ({}%)", res.raw_score, res.max_score, res.normalized_score)}
                                    </p>
                                </div>

                                <div class="space-y-2 text-xs">
                                    {[
                                        ("Carga Cognitiva / Rumia", res.cognitive_percent, "bg-indigo-500"),
                                        ("Tensión Somática", res.somatic_percent, "bg-teal-400"),
                                        ("Reactividad al Estrés", res.stress_percent, "bg-amber-400"),
                                    ].into_iter().map(|(lbl, pct, bar)| view! {
                                        <div class="space-y-1">
                                            <div class="flex justify-between">
                                                <span class="text-slate-300">{lbl}</span>
                                                <span class="font-bold text-white tabular-nums">{format!("{pct}%")}</span>
                                            </div>
                                            <div class="h-2 rounded-full bg-slate-800 overflow-hidden">
                                                <div class=format!("h-full rounded-full {bar}") style=format!("width: {pct}%") />
                                            </div>
                                        </div>
                                    }).collect_view()}
                                </div>

                                <div class="rounded-2xl bg-teal-950/40 border border-teal-700/40 p-3.5 space-y-1.5 text-xs text-teal-200">
                                    <p class="font-bold">"Recomendaciones Tácticas:"</p>
                                    {res.recommendations.into_iter().map(|r| view! { <p>{format!("• {r}")}</p> }).collect_view()}
                                </div>

                                <div class="flex gap-2">
                                    <button
                                        type="button"
                                        class="flex-1 py-2.5 rounded-xl bg-teal-950/70 border border-teal-600/50 text-teal-300 text-xs font-bold"
                                        on:click=move |_| store.active_modal.set(ActiveModal::ZenBubblePop)
                                    >
                                        "🫧 Zen Bubble Pop"
                                    </button>
                                    <button
                                        type="button"
                                        class="flex-1 py-2.5 rounded-xl bg-rose-950/70 border border-rose-600/50 text-rose-300 text-xs font-bold"
                                        on:click=move |_| store.active_modal.set(ActiveModal::GroundingSos)
                                    >
                                        "🖐️ Grounding SOS"
                                    </button>
                                </div>
                            </div>
                        }.into_any()
                    } else {
                        let qs = questions_for(kind.get());
                        let cur_idx = q_idx.get();
                        let q = qs.get(cur_idx).cloned();
                        let total = qs.len();
                        let pct = ((cur_idx + 1) * 100) / total.max(1);
                        view! {
                            <div class="space-y-4">
                                <div class="space-y-1">
                                    <div class="flex justify-between text-[11px] text-slate-400 tabular-nums">
                                        <span>{format!("Pregunta {} de {total}", cur_idx + 1)}</span>
                                        <span>{format!("{pct}%")}</span>
                                    </div>
                                    <div class="h-1.5 rounded-full bg-slate-800 overflow-hidden">
                                        <div class="h-full theme-progress-bar rounded-full" style=format!("width: {pct}%") />
                                    </div>
                                </div>

                                {q.map(|item| view! {
                                    <div class="space-y-3">
                                        <p class="text-sm font-bold text-white leading-snug">{item.text}</p>
                                        <p class="text-[11px] text-slate-400 italic">{item.explanation}</p>
                                        <div class="space-y-2">
                                            {ANSWER_OPTIONS_ES.into_iter().map(|(val, lbl)| view! {
                                                <button
                                                    type="button"
                                                    class="w-full text-left px-4 py-3 rounded-xl bg-slate-950/80 border border-slate-800 hover:border-teal-500/60 text-xs font-semibold text-slate-200 active-bounce"
                                                    on:click=move |_| choose(val)
                                                >
                                                    {format!("{val} — {lbl}")}
                                                </button>
                                            }).collect_view()}
                                        </div>
                                    </div>
                                })}

                                <Show when=move || { q_idx.get() > 0 }>
                                    <button
                                        type="button"
                                        class="text-xs text-slate-400 hover:text-white"
                                        on:click=move |_| q_idx.update(|i| *i = i.saturating_sub(1))
                                    >
                                        "← Pregunta anterior"
                                    </button>
                                </Show>
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

/// Daily Anxiety Check-In Modal (1-10 slider, 10 symptoms, 9 triggers, 120-char note).
#[component]
pub fn DailyAnxietyCheckInModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let today = today_iso();
    let existing = store
        .anxiety_logs
        .get_untracked()
        .into_iter()
        .find(|l| l.date == today);

    let anxiety_score = RwSignal::new(existing.as_ref().map_or(4u8, |l| l.score));
    let symptoms = RwSignal::new(
        existing
            .as_ref()
            .map_or_else(Vec::new, |l| l.symptoms.clone()),
    );
    let trigger = RwSignal::new(
        existing
            .as_ref()
            .map_or_else(|| ANXIETY_TRIGGERS[7].to_owned(), |l| l.trigger.clone()),
    );
    let notes = RwSignal::new(
        existing
            .as_ref()
            .map_or_else(String::new, |l| l.notes.clone()),
    );

    let tier_label = move || match anxiety_score.get() {
        1..=2 => "🌿 Paz Profunda",
        3..=4 => "✨ Calma Activa",
        5..=6 => "⚡ Inquietud Leve",
        7..=8 => "🔥 Ansiedad Elevada",
        _ => "🚨 Sobrecarga Crítica",
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/85 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card anxiety-modal-card rounded-3xl p-5 space-y-4 max-h-[90vh] overflow-y-auto animate-fade-in">
                <div class="flex items-center justify-between">
                    <h3 class="text-base font-black text-white">"📝 Check-in Diario de Ansiedad"</h3>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-4 text-center space-y-2">
                    <p class="text-3xl font-black text-teal-300 tabular-nums">{move || format!("{}/10", anxiety_score.get())}</p>
                    <p class="text-xs font-bold text-slate-200">{tier_label}</p>
                    <input
                        type="range"
                        min="1"
                        max="10"
                        class="w-full"
                        prop:value=move || anxiety_score.get().to_string()
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                anxiety_score.set(v);
                            }
                        }
                    />
                </div>

                <div class="space-y-2">
                    <p class="text-xs font-bold text-slate-300">"Síntomas presentes:"</p>
                    <div class="flex flex-wrap gap-1.5">
                        {ANXIETY_SYMPTOMS.into_iter().map(|sym| view! {
                            <button
                                type="button"
                                class=move || if symptoms.get().iter().any(|s| s == sym) {
                                    "px-2.5 py-1 rounded-full bg-teal-600 text-white text-[11px] font-bold"
                                } else {
                                    "px-2.5 py-1 rounded-full bg-slate-900 border border-slate-800 text-[11px] text-slate-400"
                                }
                                on:click=move |_| {
                                    symptoms.update(|list| {
                                        if let Some(pos) = list.iter().position(|s| s == sym) {
                                            list.remove(pos);
                                        } else {
                                            list.push(sym.to_owned());
                                        }
                                    });
                                }
                            >
                                {sym}
                            </button>
                        }).collect_view()}
                    </div>
                </div>

                <div>
                    <label class="text-xs font-bold text-slate-300">"Detonante principal"</label>
                    <select
                        class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                        on:change=move |ev| trigger.set(event_target_value(&ev))
                    >
                        {ANXIETY_TRIGGERS.into_iter().map(|tr| view! {
                            <option value=tr selected=move || trigger.get() == tr>{tr}</option>
                        }).collect_view()}
                    </select>
                </div>

                <div>
                    <label class="text-xs font-bold text-slate-300">"Nota breve (máx. 120 caracteres)"</label>
                    <input
                        type="text"
                        maxlength="120"
                        placeholder="¿Qué te ayudó o qué detonó el estado hoy?"
                        class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                        prop:value=move || notes.get()
                        on:input=move |ev| notes.set(event_target_value(&ev))
                    />
                </div>

                <button
                    type="button"
                    class="w-full py-3 rounded-xl theme-btn-primary text-xs font-bold"
                    on:click=move |_| {
                        store.record_daily_anxiety(DailyAnxietyLog {
                            date: today_iso(),
                            score: anxiety_score.get_untracked(),
                            symptoms: symptoms.get_untracked(),
                            trigger: trigger.get_untracked(),
                            notes: notes.get_untracked(),
                        });
                        audio::play_celebration_chime();
                        store.active_modal.set(ActiveModal::None);
                        store.notify("Check-in diario registrado.");
                    }
                >
                    "💾 Guardar Check-in"
                </button>
            </div>
        </div>
    }
}

/// 3-Tab Emergency Grounding SOS Modal (5-4-3-2-1 + 60s Physiological Sigh + Cognitive Reframing).
#[component]
pub fn GroundingSOSModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let tab = RwSignal::new(0u8);
    let step_idx = RwSignal::new(0usize);
    let checked_count = RwSignal::new(0usize);
    let sigh_secs = RwSignal::new(60u32);
    let sigh_running = RwSignal::new(false);

    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));

    let steps = [
        (5usize, "👀 5 cosas que VES a tu alrededor"),
        (4usize, "✋ 4 texturas que puedes TOCAR ahora"),
        (3usize, "👂 3 sonidos que ESCUCHAS en este instante"),
        (2usize, "👃 2 aromas que percibes"),
        (1usize, "💚 1 cosa por la que agradeces hoy"),
    ];

    let start_sigh = move |_| {
        if sigh_running.get_untracked() {
            sigh_running.set(false);
            return;
        }
        sigh_secs.set(60);
        sigh_running.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            audio::play_tone(528.0, None, 1.0, 0.08, false);
            while alive.get_untracked() && sigh_running.get_untracked() {
                gloo_timers::future::TimeoutFuture::new(1000).await;
                if !alive.get_untracked() || !sigh_running.get_untracked() {
                    break;
                }
                let rem = sigh_secs.get_untracked();
                if rem <= 1 {
                    sigh_secs.set(0);
                    sigh_running.set(false);
                    audio::play_zen_completion_chord();
                    store.record_zen_session(ZenSessionRecord {
                        id: format!("sigh-{}", Utc::now().timestamp_millis()),
                        date: today_iso(),
                        game_type: ZenGameType::PhysiologicalSigh,
                        duration_seconds: 60,
                        metric_achieved: 1,
                    });
                    break;
                }
                sigh_secs.set(rem - 1);
                if rem.is_multiple_of(9) {
                    audio::play_tone(396.0, None, 1.0, 0.07, false);
                }
            }
        });
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/90 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card anxiety-modal-card rounded-3xl p-5 space-y-4 border border-rose-500/40 animate-fade-in">
                <div class="flex items-center justify-between">
                    <h3 class="text-base font-black text-rose-300">"🚨 Protocolo SOS Calma Rápida"</h3>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="grid grid-cols-3 gap-1.5">
                    {[(0u8, "5-4-3-2-1"), (1u8, "Suspiro 60s"), (2u8, "Reencuadre")].into_iter().map(|(t, lbl)| view! {
                        <button
                            type="button"
                            class=move || if tab.get() == t {
                                "py-2 rounded-xl theme-btn-primary text-xs font-bold"
                            } else {
                                "py-2 rounded-xl bg-slate-900 border border-slate-800 text-xs text-slate-400"
                            }
                            on:click=move |_| tab.set(t)
                        >
                            {lbl}
                        </button>
                    }).collect_view()}
                </div>

                <Show when=move || tab.get() == 0>
                    {move || {
                        let s = step_idx.get();
                        if s >= steps.len() {
                            view! {
                                <div class="rounded-2xl bg-emerald-950/50 border border-emerald-700/50 p-5 text-center space-y-3">
                                    <div class="text-3xl">"🌿"</div>
                                    <p class="font-black text-white">"Aterrizaje Sensorial Completado"</p>
                                    <p class="text-xs text-slate-300">"Tu sistema nervioso volvió al presente."</p>
                                    <button
                                        type="button"
                                        class="px-4 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                                    >
                                        "Volver en calma"
                                    </button>
                                </div>
                            }.into_any()
                        } else {
                            let (needed, prompt) = steps[s];
                            let done_so_far = checked_count.get();
                            view! {
                                <div class="space-y-4 text-center py-2">
                                    <p class="text-sm font-black text-white">{prompt}</p>
                                    <p class="text-xs text-slate-400 tabular-nums">{format!("Identificados: {done_so_far}/{needed}")}</p>
                                    <div class="flex justify-center gap-2 flex-wrap">
                                        {(0..needed).map(|idx_btn| {
                                            let is_done = idx_btn < done_so_far;
                                            view! {
                                                <button
                                                    type="button"
                                                    class=if is_done {
                                                        "w-12 h-12 rounded-2xl bg-emerald-500 text-slate-950 font-black text-lg"
                                                    } else {
                                                        "w-12 h-12 rounded-2xl bg-slate-900 border border-slate-700 text-slate-300 font-bold"
                                                    }
                                                    on:click=move |_| {
                                                        audio::play_bubble_chime(idx_btn + 1);
                                                        audio::vibrate_ms(14);
                                                        let next_c = checked_count.get_untracked() + 1;
                                                        if next_c >= needed {
                                                            checked_count.set(0);
                                                            let next_s = step_idx.get_untracked() + 1;
                                                            step_idx.set(next_s);
                                                            if next_s >= 5 {
                                                                audio::play_zen_completion_chord();
                                                                store.record_zen_session(ZenSessionRecord {
                                                                    id: format!("ground-{}", Utc::now().timestamp_millis()),
                                                                    date: today_iso(),
                                                                    game_type: ZenGameType::Grounding54321,
                                                                    duration_seconds: 90,
                                                                    metric_achieved: 5,
                                                                });
                                                            }
                                                        } else {
                                                            checked_count.set(next_c);
                                                        }
                                                    }
                                                >
                                                    {if is_done { "✓" } else { "+" }}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            }.into_any()
                        }
                    }}
                </Show>

                <Show when=move || tab.get() == 1>
                    <div class="text-center space-y-4 py-3">
                        <div class="w-36 h-36 mx-auto rounded-full bg-teal-500/20 border-2 border-teal-400 flex flex-col items-center justify-center animate-breathe-circle">
                            <span class="text-[11px] font-bold text-teal-200">"2 Inh + 1 Exh Larga"</span>
                            <span class="text-3xl font-black text-white tabular-nums">{move || format!("{}s", sigh_secs.get())}</span>
                        </div>
                        <button
                            type="button"
                            class="w-full py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                            on:click=start_sigh
                        >
                            {move || if sigh_running.get() { "⏸️ Detener Suspiro" } else { "▶️ Iniciar 60s Suspiro Fisiológico" }}
                        </button>
                    </div>
                </Show>

                <Show when=move || tab.get() == 2>
                    <div class="space-y-2.5 text-xs">
                        <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3.5">
                            <p class="font-bold text-teal-300">"1. Hecho vs Pensamiento"</p>
                            <p class="text-slate-300 mt-1">"Un pensamiento ansioso es una hipótesis nerviosa, no una predicción real."</p>
                        </div>
                        <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3.5">
                            <p class="font-bold text-indigo-300">"2. Probabilidad Real (85% / 15%)"</p>
                            <p class="text-slate-300 mt-1">"El 85% de los escenarios catastróficos nunca ocurren; el 15% restante los resuelves cuando llegan."</p>
                        </div>
                        <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3.5">
                            <p class="font-bold text-emerald-300">"3. Acción de 5 Minutos"</p>
                            <p class="text-slate-300 mt-1">"Elige una sola micro-acción física ahora (agua, caminar o marcar 1 hábito de 5 min)."</p>
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}

#[derive(Clone, PartialEq)]
struct BubbleItem {
    id: usize,
    label: String,
    x: f64,
    y: f64,
    speed: f64,
    palette_idx: usize,
}

/// Zen Bubble Pop anti-rumination game with 26 positive affirmations + Solfeggio pentatonic chimes.
#[component]
pub fn ZenBubblePopGame() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let affirmation_mode = RwSignal::new(true);
    let popped = RwSignal::new(0u32);
    let next_id = RwSignal::new(10usize);

    let make_bubble = move |id: usize, y_pos: f64| BubbleItem {
        id,
        label: ZEN_AFFIRMATIONS[id % ZEN_AFFIRMATIONS.len()].to_owned(),
        x: 10.0 + ((id * 17) % 72) as f64,
        y: y_pos,
        speed: 0.7 + ((id % 4) as f64) * 0.2,
        palette_idx: id % 5,
    };

    let bubbles = RwSignal::new(
        (0..7)
            .map(|i| make_bubble(i, 20.0 + (i as f64) * 11.0))
            .collect::<Vec<_>>(),
    );

    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));

    wasm_bindgen_futures::spawn_local(async move {
        while alive.get_untracked() {
            gloo_timers::future::TimeoutFuture::new(80).await;
            if !alive.get_untracked() {
                break;
            }
            bubbles.update(|list| {
                for b in list.iter_mut() {
                    b.y -= b.speed;
                    if b.y < -8.0 {
                        b.y = 96.0;
                    }
                }
            });
        }
    });

    let palettes = [
        "from-teal-500/80 to-cyan-600/80 border-teal-300/60",
        "from-indigo-500/80 to-violet-600/80 border-indigo-300/60",
        "from-emerald-500/80 to-teal-600/80 border-emerald-300/60",
        "from-sky-500/80 to-blue-600/80 border-sky-300/60",
        "from-purple-500/80 to-fuchsia-600/80 border-purple-300/60",
    ];

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/90 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card zen-game-card rounded-3xl p-5 space-y-4 animate-fade-in">
                <div class="flex items-center justify-between">
                    <div>
                        <h3 class="text-base font-black text-white">"🫧 Zen Bubble Pop"</h3>
                        <p class="text-[11px] text-teal-300 tabular-nums">
                            {move || format!("Calma: {}% ({} burbujas)", (popped.get() * 5).min(100), popped.get())}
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

                <div class="flex gap-2">
                    <button
                        type="button"
                        class=move || if affirmation_mode.get() { "flex-1 py-1.5 rounded-xl theme-btn-primary text-xs font-bold" } else { "flex-1 py-1.5 rounded-xl bg-slate-900 text-xs text-slate-400" }
                        on:click=move |_| affirmation_mode.set(true)
                    >
                        "Afirmaciones"
                    </button>
                    <button
                        type="button"
                        class=move || if affirmation_mode.get() { "flex-1 py-1.5 rounded-xl bg-slate-900 text-xs text-slate-400" } else { "flex-1 py-1.5 rounded-xl theme-btn-primary text-xs font-bold" }
                        on:click=move |_| affirmation_mode.set(false)
                    >
                        "Flujo Libre"
                    </button>
                </div>

                <div class="relative h-72 rounded-2xl bg-slate-950/80 border border-slate-800 overflow-hidden">
                    {move || bubbles.get().into_iter().map(|b| {
                        let bid = b.id;
                        let pal = palettes[b.palette_idx % palettes.len()];
                        let text = if affirmation_mode.get() { b.label } else { "💚".to_owned() };
                        view! {
                            <button
                                type="button"
                                class=format!("absolute px-3 py-2 rounded-full bg-gradient-to-br {pal} border text-[10px] font-bold text-white shadow-lg max-w-36 leading-tight active-bounce")
                                style=format!("left: {:.1}%; top: {:.1}%;", b.x, b.y)
                                on:click=move |_| {
                                    audio::play_bubble_chime(bid);
                                    audio::vibrate_ms(20);
                                    popped.update(|c| *c += 1);
                                    let nid = next_id.get_untracked();
                                    next_id.set(nid + 1);
                                    bubbles.update(|list| {
                                        if let Some(pos) = list.iter().position(|item| item.id == bid) {
                                            list[pos] = make_bubble(nid, 96.0);
                                        }
                                    });
                                }
                            >
                                {text}
                            </button>
                        }
                    }).collect_view()}
                </div>

                <button
                    type="button"
                    class="w-full py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                    on:click=move |_| {
                        let count = popped.get_untracked();
                        store.record_zen_session(ZenSessionRecord {
                            id: format!("bubble-{}", Utc::now().timestamp_millis()),
                            date: today_iso(),
                            game_type: ZenGameType::BubblePop,
                            duration_seconds: count.saturating_mul(3).max(15),
                            metric_achieved: count,
                        });
                        audio::play_zen_completion_chord();
                        store.active_modal.set(ActiveModal::None);
                        store.notify("Sesión Zen Bubble Pop guardada.");
                    }
                >
                    "✅ Finalizar Sesión"
                </button>
            </div>
        </div>
    }
}

const COLOR_PALETTES: [(&str, [&str; 7]); 4] = [
    (
        "Atardecer Índigo",
        [
            "#312e81", "#4338ca", "#6366f1", "#818cf8", "#a78bfa", "#c084fc", "#e879f9",
        ],
    ),
    (
        "Océano Pacífico",
        [
            "#0c4a6e", "#0369a1", "#0284c7", "#0ea5e9", "#38bdf8", "#2dd4bf", "#5eead4",
        ],
    ),
    (
        "Lavanda Mística",
        [
            "#4c1d95", "#5b21b6", "#7c3aed", "#8b5cf6", "#a78bfa", "#c4b5fd", "#ddd6fe",
        ],
    ),
    (
        "Bosque Zen",
        [
            "#064e3b", "#065f46", "#047857", "#059669", "#10b981", "#34d399", "#6ee7b7",
        ],
    ),
];

/// Color Harmony chromatic sorting game (4 palettes x 7 tiles, fixed first & last anchors).
#[component]
pub fn ColorHarmonyGame() -> impl IntoView {
    let store = expect_context::<AppStore>();

    let palette_idx = RwSignal::new(0usize);
    let order = RwSignal::new(vec![0usize, 4, 2, 5, 1, 3, 6]);
    let selected = RwSignal::new(Option::<usize>::None);
    let moves = RwSignal::new(0u32);
    let won = RwSignal::new(false);

    let reset_palette = move |idx: usize| {
        palette_idx.set(idx);
        order.set(vec![0, 4, 2, 5, 1, 3, 6]);
        selected.set(None);
        moves.set(0);
        won.set(false);
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/90 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card zen-game-card rounded-3xl p-5 space-y-4 animate-fade-in">
                <div class="flex items-center justify-between">
                    <div>
                        <h3 class="text-base font-black text-white">"🎨 Color Harmony"</h3>
                        <p class="text-[11px] text-slate-400">
                            {move || format!("{} • Movimientos: {}", COLOR_PALETTES[palette_idx.get()].0, moves.get())}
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

                <div class="flex gap-1.5 overflow-x-auto">
                    {(0..4).map(|i| view! {
                        <button
                            type="button"
                            class=move || if palette_idx.get() == i {
                                "shrink-0 px-2.5 py-1 rounded-full theme-btn-primary text-[11px] font-bold"
                            } else {
                                "shrink-0 px-2.5 py-1 rounded-full bg-slate-900 text-[11px] text-slate-400"
                            }
                            on:click=move |_| reset_palette(i)
                        >
                            {COLOR_PALETTES[i].0}
                        </button>
                    }).collect_view()}
                </div>

                <p class="text-xs text-slate-300 text-center">
                    "Ordena el gradiente de arriba a abajo. El primero y el último están fijos (🔒)."
                </p>

                <div class="space-y-1.5">
                    {move || {
                        let colors = COLOR_PALETTES[palette_idx.get()].1;
                        order.get().into_iter().enumerate().map(|(pos, color_idx)| {
                            let fixed = pos == 0 || pos == 6;
                            let is_sel = selected.get() == Some(pos);
                            let hex = colors[color_idx];
                            view! {
                                <button
                                    type="button"
                                    disabled=fixed
                                    class=if is_sel {
                                        "w-full h-11 rounded-xl border-2 border-white scale-[1.02] transition flex items-center justify-center text-xs font-bold text-white shadow-lg"
                                    } else {
                                        "w-full h-11 rounded-xl border border-white/10 transition flex items-center justify-center text-xs font-bold text-white"
                                    }
                                    style=format!("background-color: {hex};")
                                    on:click=move |_| {
                                        if fixed { return; }
                                        audio::play_bubble_chime(pos);
                                        audio::vibrate_ms(14);
                                        if let Some(first) = selected.get_untracked() {
                                            if first != pos {
                                                let mut next = order.get_untracked();
                                                next.swap(first, pos);
                                                let is_solved = next.iter().enumerate().all(|(i, &v)| i == v);
                                                order.set(next);
                                                moves.update(|m| *m += 1);
                                                if is_solved {
                                                    won.set(true);
                                                    audio::play_zen_completion_chord();
                                                    store.record_zen_session(ZenSessionRecord {
                                                        id: format!("color-{}", Utc::now().timestamp_millis()),
                                                        date: today_iso(),
                                                        game_type: ZenGameType::ColorFlow,
                                                        duration_seconds: 60,
                                                        metric_achieved: moves.get_untracked(),
                                                    });
                                                }
                                            }
                                            selected.set(None);
                                        } else {
                                            selected.set(Some(pos));
                                        }
                                    }
                                >
                                    {if fixed { "🔒" } else if is_sel { "⇄" } else { "" }}
                                </button>
                            }
                        }).collect_view()
                    }}
                </div>

                <Show when=move || won.get()>
                    <div class="rounded-2xl bg-emerald-950/60 border border-emerald-600/50 p-3 text-center text-xs font-bold text-emerald-300">
                        "✨ ¡Armonía Cromática Completada!"
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// Zen Path Tracing Game: HTML5 `<canvas>` Bernoulli Lemniscate `∞` with live 432Hz modulated hum.
#[component]
pub fn ZenPathTracingGame() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let angle = RwSignal::new(0.0_f64);
    let orbits = RwSignal::new(0u32);
    let tracing_active = RwSignal::new(false);

    on_cleanup(audio::stop_trace_hum);

    let draw_frame = move |t: f64| {
        let Some(canvas) = canvas_ref.get_untracked() else {
            return;
        };
        let Ok(Some(raw_ctx)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = raw_ctx.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };
        let width = f64::from(canvas.width());
        let height = f64::from(canvas.height());
        let cx = width / 2.0;
        let cy = height / 2.0;
        let radius = 120.0;

        ctx.clear_rect(0.0, 0.0, width, height);

        // Draw faint ∞ guide track
        ctx.begin_path();
        ctx.set_stroke_style_str("rgba(148, 163, 184, 0.25)");
        ctx.set_line_width(6.0);
        for idx in 0..=180 {
            let theta = (f64::from(idx) / 180.0) * std::f64::consts::TAU;
            let denom = 1.0 + theta.sin().powi(2);
            let px = cx + (radius * theta.cos()) / denom;
            let py = cy + (radius * theta.sin() * theta.cos()) / denom;
            if idx == 0 {
                ctx.move_to(px, py);
            } else {
                ctx.line_to(px, py);
            }
        }
        ctx.stroke();

        // Draw glowing cyan orb along lemniscate
        let denom = 1.0 + t.sin().powi(2);
        let ox = cx + (radius * t.cos()) / denom;
        let oy = cy + (radius * t.sin() * t.cos()) / denom;
        ctx.begin_path();
        ctx.set_fill_style_str("#22d3ee");
        let _ = ctx.arc(ox, oy, 11.0, 0.0, std::f64::consts::TAU);
        ctx.fill();
    };

    Effect::new(move |_| {
        draw_frame(angle.get());
    });

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/90 backdrop-blur-md flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card zen-game-card rounded-3xl p-5 space-y-4 text-center animate-fade-in">
                <div class="flex items-center justify-between">
                    <div class="text-left">
                        <h3 class="text-base font-black text-white">"∞ Trazado Zen Infinito"</h3>
                        <p class="text-[11px] text-cyan-300 tabular-nums">
                            {move || format!("Órbitas completadas: {}", orbits.get())}
                        </p>
                    </div>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| {
                            audio::stop_trace_hum();
                            store.active_modal.set(ActiveModal::None);
                        }
                    >
                        "✕"
                    </button>
                </div>

                <p class="text-xs text-slate-400">
                    "Mantén presionado y desliza lentamente sobre el lienzo para guiar el orbe 432Hz."
                </p>

                <canvas
                    node_ref=canvas_ref
                    width="340"
                    height="240"
                    class="w-full rounded-2xl bg-slate-950 border border-cyan-800/50 touch-none cursor-crosshair"
                    on:pointerdown=move |_| {
                        tracing_active.set(true);
                        audio::start_trace_hum(432.0);
                    }
                    on:pointerup=move |_| {
                        tracing_active.set(false);
                        audio::stop_trace_hum();
                    }
                    on:pointerleave=move |_| {
                        tracing_active.set(false);
                        audio::stop_trace_hum();
                    }
                    on:pointermove=move |_| {
                        if !tracing_active.get_untracked() {
                            return;
                        }
                        let next = angle.get_untracked() + 0.08;
                        if next >= std::f64::consts::TAU {
                            angle.set(next - std::f64::consts::TAU);
                            orbits.update(|o| *o += 1);
                            audio::play_bubble_chime(3);
                            audio::vibrate_ms(18);
                        } else {
                            angle.set(next);
                        }
                        let freq = 432.0 + (next.sin() as f32) * 24.0;
                        audio::update_trace_hum(freq);
                    }
                />

                <button
                    type="button"
                    class="w-full py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                    on:click=move |_| {
                        audio::stop_trace_hum();
                        let count = orbits.get_untracked();
                        store.record_zen_session(ZenSessionRecord {
                            id: format!("trace-{}", Utc::now().timestamp_millis()),
                            date: today_iso(),
                            game_type: ZenGameType::ZenTrace,
                            duration_seconds: count.saturating_mul(12).max(20),
                            metric_achieved: count,
                        });
                        store.active_modal.set(ActiveModal::None);
                        store.notify("Sesión Trazado Zen registrada.");
                    }
                >
                    "✅ Guardar Sesión Zen"
                </button>
            </div>
        </div>
    }
}
