use chrono::Utc;
use leptos::prelude::*;
use taskia_shared::vision::{
    BrianTracyGoal, GOAL_CATEGORIES, VISION_AREAS, VisionCard, default_brian_tracy_goals,
    evaluate_grill_me_3p,
};

use crate::audio;
use crate::state::{ActiveModal, ActiveTab, AppStore};

/// 4-Step Adversarial "Grill Me" 3P Goal Discovery Wizard.
#[component]
pub fn GrillMeModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let step = RwSignal::new(0u8);
    let area = RwSignal::new(VISION_AREAS[0].to_owned());
    let title = RwSignal::new(String::new());
    let why = RwSignal::new(String::new());
    let deadline = RwSignal::new("2026-12-31".to_owned());

    let critique = Memo::new(move |_| evaluate_grill_me_3p(&title.get()));

    let on_finish = move |_| {
        let t = title.get_untracked().trim().to_owned();
        if t.is_empty() {
            return;
        }
        let mut cards = store.vision_cards.get_untracked();
        cards.insert(
            0,
            VisionCard {
                id: format!("v-{}", Utc::now().timestamp_millis()),
                area: area.get_untracked(),
                title: t,
                why: why.get_untracked().trim().to_owned(),
                deadline: deadline.get_untracked(),
                progress: 10,
            },
        );
        store.save_vision_cards(cards);
        audio::play_celebration_chime();
        store.active_tab.set(ActiveTab::Vision);
        store.active_modal.set(ActiveModal::None);
        store.notify("Nueva meta 3P agregada al Vision Board.");
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card rounded-3xl p-5 space-y-4 animate-fade-in">
                <div class="flex items-center justify-between">
                    <div>
                        <p class="text-[10px] font-bold uppercase text-amber-400">
                            {move || format!("GRILL ME WIZARD • PASO {}/4", step.get() + 1)}
                        </p>
                        <h3 class="text-base font-black text-white">"🔥 Forja una Meta 3P Innegociable"</h3>
                    </div>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <Show when=move || step.get() == 0>
                    <div class="space-y-2.5">
                        <p class="text-xs text-slate-300">"1. ¿En qué área darás un salto cuántico?"</p>
                        <div class="grid grid-cols-2 gap-2">
                            {VISION_AREAS.into_iter().map(|a| view! {
                                <button
                                    type="button"
                                    class=move || if area.get() == a {
                                        "p-3 rounded-xl border-2 border-indigo-400 bg-indigo-950/50 text-xs font-bold text-white"
                                    } else {
                                        "p-3 rounded-xl border border-slate-800 bg-slate-950/60 text-xs text-slate-300"
                                    }
                                    on:click=move |_| area.set(a.to_owned())
                                >
                                    {a}
                                </button>
                            }).collect_view()}
                        </div>
                    </div>
                </Show>

                <Show when=move || step.get() == 1>
                    <div class="space-y-3">
                        <p class="text-xs text-slate-300">
                            "2. Redacta tu meta en Fórmula 3P (Presente, Positivo, Personal + Métrica):"
                        </p>
                        <textarea
                            rows="3"
                            placeholder="Ej. Yo entreno fuerza funcional 4 días por semana con excelencia"
                            class="w-full rounded-xl bg-slate-950 border border-slate-700 p-3 text-xs text-white"
                            prop:value=move || title.get()
                            on:input=move |ev| title.set(event_target_value(&ev))
                        />
                        {move || {
                            let c = critique.get();
                            if title.get().trim().is_empty() {
                                return view! { <div /> }.into_any();
                            }
                            if c.is_valid_3p {
                                view! {
                                    <div class="rounded-xl bg-emerald-950/60 border border-emerald-700/50 p-3 text-xs text-emerald-300">
                                        "✅ Fórmula 3P Élite aprobada por el Coach."
                                    </div>
                                }.into_any()
                            } else {
                                let suggestion = c.suggested_rewrite.clone();
                                view! {
                                    <div class="rounded-xl bg-amber-950/60 border border-amber-700/50 p-3 space-y-2 text-xs text-amber-200">
                                        <p class="font-bold">"⚡ Crítica Adversarial del Coach:"</p>
                                        <ul class="list-disc pl-4 space-y-1 text-[11px]">
                                            {c.issues.into_iter().map(|i| view! { <li>{i}</li> }).collect_view()}
                                        </ul>
                                        <div class="pt-1 flex items-center justify-between gap-2 border-t border-amber-800/50">
                                            <span class="text-[11px] italic truncate">{suggestion.clone()}</span>
                                            <button
                                                type="button"
                                                class="px-2.5 py-1 rounded-lg bg-amber-500 text-slate-950 font-bold text-[11px] shrink-0"
                                                on:click=move |_| title.set(suggestion.clone())
                                            >
                                                "Aplicar"
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                </Show>

                <Show when=move || step.get() == 2>
                    <div class="space-y-2.5">
                        <p class="text-xs text-slate-300">
                            "3. Por Qué Profundo: ¿Qué pierdes si NO logras esta meta?"
                        </p>
                        <textarea
                            rows="3"
                            placeholder="Escribe el dolor real de no actuar y el propósito profundo..."
                            class="w-full rounded-xl bg-slate-950 border border-slate-700 p-3 text-xs text-white"
                            prop:value=move || why.get()
                            on:input=move |ev| why.set(event_target_value(&ev))
                        />
                    </div>
                </Show>

                <Show when=move || step.get() == 3>
                    <div class="space-y-2.5">
                        <p class="text-xs text-slate-300">"4. Fecha Límite Innegociable:"</p>
                        <input
                            type="date"
                            class="w-full rounded-xl bg-slate-950 border border-slate-700 p-3 text-sm text-white"
                            prop:value=move || deadline.get()
                            on:input=move |ev| deadline.set(event_target_value(&ev))
                        />
                    </div>
                </Show>

                <div class="flex justify-between gap-2 pt-2">
                    <button
                        type="button"
                        disabled=move || step.get() == 0
                        class="px-4 py-2 rounded-xl bg-slate-800 text-xs font-bold text-slate-300 disabled:opacity-40"
                        on:click=move |_| step.update(|s| *s = s.saturating_sub(1))
                    >
                        "← Atrás"
                    </button>
                    {move || if step.get() < 3 {
                        view! {
                            <button
                                type="button"
                                class="px-5 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                                on:click=move |_| step.update(|s| *s += 1)
                            >
                                "Siguiente →"
                            </button>
                        }.into_any()
                    } else {
                        view! {
                            <button
                                type="button"
                                class="px-5 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                                on:click=on_finish
                            >
                                "💾 Guardar Meta 3P"
                            </button>
                        }.into_any()
                    }}
                </div>
            </div>
        </div>
    }
}

/// Vision Card Editor (fixes legacy persistence bug by updating `vision_cards` and `localStorage`).
#[component]
pub fn VisionCardEditModal(card: VisionCard) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let card_id = card.id.clone();
    let title = RwSignal::new(card.title);
    let why = RwSignal::new(card.why);
    let deadline = RwSignal::new(card.deadline);
    let progress = RwSignal::new(card.progress);

    let id_save = card_id.clone();
    let id_delete = card_id;

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card rounded-3xl p-5 space-y-4 animate-fade-in">
                <div class="flex items-center justify-between">
                    <h3 class="text-base font-black text-white">"✏️ Editar Meta de Visión"</h3>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="space-y-3">
                    <div>
                        <label class="text-xs text-slate-400">"Meta 3P"</label>
                        <textarea
                            rows="2"
                            class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 p-2.5 text-xs text-white"
                            prop:value=move || title.get()
                            on:input=move |ev| title.set(event_target_value(&ev))
                        />
                    </div>
                    <div>
                        <label class="text-xs text-slate-400">"Por qué profundo"</label>
                        <textarea
                            rows="2"
                            class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 p-2.5 text-xs text-white"
                            prop:value=move || why.get()
                            on:input=move |ev| why.set(event_target_value(&ev))
                        />
                    </div>
                    <div>
                        <label class="text-xs text-slate-400">"Fecha límite"</label>
                        <input
                            type="date"
                            class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 p-2.5 text-xs text-white"
                            prop:value=move || deadline.get()
                            on:input=move |ev| deadline.set(event_target_value(&ev))
                        />
                    </div>
                    <div>
                        <div class="flex justify-between text-xs">
                            <span class="text-slate-400">"Avance"</span>
                            <span class="font-bold text-emerald-400 tabular-nums">{move || format!("{}%", progress.get())}</span>
                        </div>
                        <input
                            type="range"
                            min="0"
                            max="100"
                            step="5"
                            class="w-full mt-1"
                            prop:value=move || progress.get().to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                    progress.set(v);
                                }
                            }
                        />
                    </div>
                </div>

                <div class="flex justify-between gap-2 pt-2">
                    <button
                        type="button"
                        class="px-3.5 py-2 rounded-xl bg-red-950/70 border border-red-700/60 text-red-300 text-xs font-bold"
                        on:click=move |_| {
                            let mut list = store.vision_cards.get_untracked();
                            list.retain(|c| c.id != id_delete);
                            store.save_vision_cards(list);
                            store.active_modal.set(ActiveModal::None);
                        }
                    >
                        "🗑️ Eliminar"
                    </button>
                    <button
                        type="button"
                        class="px-5 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                        on:click=move |_| {
                            let list: Vec<VisionCard> = store
                                .vision_cards
                                .get_untracked()
                                .into_iter()
                                .map(|mut c| {
                                    if c.id == id_save {
                                        c.title = title.get_untracked();
                                        c.why = why.get_untracked();
                                        c.deadline = deadline.get_untracked();
                                        c.progress = progress.get_untracked();
                                    }
                                    c
                                })
                                .collect();
                            store.save_vision_cards(list);
                            store.active_modal.set(ActiveModal::None);
                            store.notify("Meta de visión guardada.");
                        }
                    >
                        "💾 Guardar Cambios"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Brian Tracy 10 Official Goals Reference & Editor Modal.
#[component]
pub fn GoalsReferenceModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let edit_mode = RwSignal::new(false);
    let new_goal_text = RwSignal::new(String::new());
    let new_goal_cat = RwSignal::new(GOAL_CATEGORIES[0].to_owned());

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card rounded-3xl overflow-hidden max-h-[88vh] flex flex-col animate-fade-in">
                <div class="p-4 border-b border-slate-800 flex items-center justify-between gap-2">
                    <div>
                        <h3 class="text-base font-black text-white">"✍️ 10 Metas Oficiales (Brian Tracy 3P)"</h3>
                        <p class="text-[11px] text-slate-400">"Escríbelas a mano en tu cuaderno cada mañana sin mirar ayer."</p>
                    </div>
                    <div class="flex gap-1.5">
                        <button
                            type="button"
                            class="px-2.5 py-1.5 rounded-lg bg-slate-800 text-xs font-bold text-slate-200"
                            on:click=move |_| edit_mode.update(|v| *v = !*v)
                        >
                            {move || if edit_mode.get() { "Listo" } else { "Editar" }}
                        </button>
                        <button
                            type="button"
                            class="w-8 h-8 rounded-lg bg-slate-800 text-slate-300 font-bold"
                            on:click=move |_| store.active_modal.set(ActiveModal::None)
                        >
                            "✕"
                        </button>
                    </div>
                </div>

                <div class="p-4 overflow-y-auto space-y-2.5">
                    {move || store.goals.get().into_iter().map(|g| {
                        let gid = g.id;
                        view! {
                            <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3 flex items-start justify-between gap-2">
                                <div class="space-y-1">
                                    <div class="flex items-center gap-2">
                                        <span class="text-xs font-black text-amber-400 tabular-nums">{format!("#{}", g.id)}</span>
                                        <span class="theme-badge px-2 py-0.5 rounded text-[10px] font-bold">{g.category}</span>
                                        <span class="text-[10px] text-slate-500 tabular-nums">{g.deadline}</span>
                                    </div>
                                    <p class="text-xs text-slate-200 leading-relaxed">{g.text}</p>
                                </div>
                                <Show when=move || edit_mode.get()>
                                    <button
                                        type="button"
                                        class="text-xs text-red-400 font-bold px-2 py-1"
                                        on:click=move |_| {
                                            let next: Vec<BrianTracyGoal> = store
                                                .goals
                                                .get_untracked()
                                                .into_iter()
                                                .filter(|x| x.id != gid)
                                                .enumerate()
                                                .map(|(idx, mut x)| {
                                                    x.id = u32::try_from(idx + 1).unwrap_or(1);
                                                    x
                                                })
                                                .collect();
                                            store.save_goals(next);
                                        }
                                    >
                                        "✕"
                                    </button>
                                </Show>
                            </div>
                        }
                    }).collect_view()}

                    <Show when=move || edit_mode.get()>
                        <div class="rounded-2xl bg-slate-900/80 border border-slate-700 p-3 space-y-2">
                            <input
                                type="text"
                                placeholder="Nueva meta 3P (Yo ...)"
                                class="w-full rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                                prop:value=move || new_goal_text.get()
                                on:input=move |ev| new_goal_text.set(event_target_value(&ev))
                            />
                            <div class="flex gap-2">
                                <select
                                    class="flex-1 rounded-xl bg-slate-950 border border-slate-700 px-2 py-1.5 text-xs text-white"
                                    on:change=move |ev| new_goal_cat.set(event_target_value(&ev))
                                >
                                    {GOAL_CATEGORIES.into_iter().map(|c| view! { <option value=c>{c}</option> }).collect_view()}
                                </select>
                                <button
                                    type="button"
                                    class="px-3 py-1.5 rounded-xl theme-btn-primary text-xs font-bold"
                                    on:click=move |_| {
                                        let txt = new_goal_text.get_untracked().trim().to_owned();
                                        if txt.is_empty() { return; }
                                        let mut list = store.goals.get_untracked();
                                        let next_id = u32::try_from(list.len() + 1).unwrap_or(1);
                                        list.push(BrianTracyGoal {
                                            id: next_id,
                                            text: txt,
                                            deadline: "2026-12-31".to_owned(),
                                            category: new_goal_cat.get_untracked(),
                                        });
                                        store.save_goals(list);
                                        new_goal_text.set(String::new());
                                    }
                                >
                                    "+ Agregar"
                                </button>
                                <button
                                    type="button"
                                    class="px-3 py-1.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-300"
                                    on:click=move |_| {
                                        let uname = store.current_user.get_untracked().map(|u| u.username);
                                        store.save_goals(default_brian_tracy_goals(uname.as_deref()));
                                    }
                                >
                                    "Restaurar"
                                </button>
                            </div>
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}
