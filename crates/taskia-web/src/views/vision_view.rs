use leptos::prelude::*;
use taskia_shared::sla::clean_habit_title;
use taskia_shared::vision::link_habits_to_vision;

use crate::state::{ActiveModal, AppStore};

#[component]
pub fn VisionView() -> impl IntoView {
    let store = expect_context::<AppStore>();

    view! {
        <div class="space-y-5 animate-view-enter pb-28">
            <div class="healthy-card rounded-3xl p-5 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h2 class="text-lg font-black text-white">"🧭 Vision Board 3P"</h2>
                    <p class="text-xs text-slate-400">
                        "Presente • Positivo • Personal — Conectado en vivo a tus hábitos diarios."
                    </p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <button
                        type="button"
                        class="px-3.5 py-2 rounded-xl bg-amber-950/60 border border-amber-700/50 text-amber-300 text-xs font-bold active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::GoalsReference)
                    >
                        "✍️ 10 Metas Brian Tracy"
                    </button>
                    <button
                        type="button"
                        class="px-4 py-2 rounded-xl theme-btn-primary text-xs font-bold active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::GrillMe)
                    >
                        "🔥 Nuevo con Grill Me"
                    </button>
                </div>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <For
                    each=move || store.vision_cards.get()
                    key=|c| (c.id.clone(), c.progress, c.title.clone())
                    children=move |card| {
                        let card_for_edit = card.clone();
                        let card_for_link = card.clone();
                        view! {
                            <div class="healthy-card healthy-card-interactive rounded-3xl p-5 flex flex-col justify-between gap-4">
                                <div class="space-y-2">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="theme-badge px-2.5 py-1 rounded-full text-[11px] font-bold">
                                            {card.area.clone()}
                                        </span>
                                        <span class="text-[11px] text-slate-400 tabular-nums">
                                            {format!("Meta: {}", card.deadline)}
                                        </span>
                                    </div>
                                    <h3 class="text-base font-extrabold text-white leading-snug">
                                        {card.title.clone()}
                                    </h3>
                                    <p class="text-xs text-slate-400 italic">
                                        {format!("Por qué: {}", card.why)}
                                    </p>
                                </div>

                                <div class="space-y-3">
                                    {move || {
                                        let all_habits = store.habits.get();
                                        let linked = link_habits_to_vision(&card_for_link, &all_habits);
                                        let done = linked.iter().filter(|h| h.today_log.as_ref().is_some_and(|l| l.completed)).count();
                                        let preview: Vec<(String, bool)> = linked
                                            .iter()
                                            .take(3)
                                            .map(|h| (
                                                clean_habit_title(&h.title).to_owned(),
                                                h.today_log.as_ref().is_some_and(|l| l.completed),
                                            ))
                                            .collect();
                                        view! {
                                            <div class="rounded-2xl bg-slate-950/60 border border-slate-800 p-3 space-y-1.5">
                                                <div class="flex items-center justify-between text-[11px]">
                                                    <span class="font-semibold text-slate-300">"Tracción Diaria"</span>
                                                    <span class="text-emerald-400 font-bold tabular-nums">
                                                        {format!("{done}/{} listos hoy", linked.len())}
                                                    </span>
                                                </div>
                                                {if preview.is_empty() {
                                                    view! {
                                                        <p class="text-[11px] text-slate-500">
                                                            "Agrega hábitos en esta área para vincular tracción en vivo."
                                                        </p>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <div class="space-y-1">
                                                            {preview.into_iter().map(|(name, ok)| {
                                                                view! {
                                                                    <div class="text-xs flex items-center gap-1.5 text-slate-300">
                                                                        <span>{if ok { "✅" } else { "⭕" }}</span>
                                                                        <span class="truncate">{name}</span>
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    }.into_any()
                                                }}
                                            </div>
                                        }
                                    }}

                                    <div class="space-y-1">
                                        <div class="flex items-center justify-between text-xs">
                                            <span class="text-slate-400">"Avance de Visión"</span>
                                            <span class="font-bold text-white tabular-nums">{format!("{}%", card.progress)}</span>
                                        </div>
                                        <div class="h-2 rounded-full bg-slate-800 overflow-hidden">
                                            <div
                                                class="h-full theme-progress-bar rounded-full transition-all"
                                                style=format!("width: {}%", card.progress)
                                            />
                                        </div>
                                    </div>

                                    <div class="flex justify-end">
                                        <button
                                            type="button"
                                            class="px-3 py-1.5 rounded-xl bg-slate-800/80 hover:bg-slate-700 text-xs font-semibold text-slate-200"
                                            on:click=move |_| store.active_modal.set(ActiveModal::VisionEdit(card_for_edit.clone()))
                                        >
                                            "✏️ Editar"
                                        </button>
                                    </div>
                                </div>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}
