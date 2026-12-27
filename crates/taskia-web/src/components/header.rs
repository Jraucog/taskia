use leptos::prelude::*;
use taskia_shared::coaches::reactive_coach_context;
use taskia_shared::skill_tree::calculate_skill_tree;

use crate::state::{ActiveModal, AppStore};

#[component]
pub fn Header() -> impl IntoView {
    let store = expect_context::<AppStore>();

    let skill_level = Memo::new(move |_| {
        let sla = store
            .metrics
            .get()
            .map_or(85.0, |m| m.habits_meeting_sla_percent);
        calculate_skill_tree(&store.habits.get(), store.streak.get().current, sla).level
    });

    let active_coach = Memo::new(move |_| {
        store
            .current_user
            .get()
            .and_then(|u| u.coach_preference)
            .and_then(|p| p.coach_details)
            .or_else(|| store.coaches.get().into_iter().next())
    });

    view! {
        <header class="sticky top-0 z-40 safe-top pwa-standalone-header bg-slate-950/85 backdrop-blur-xl border-b border-slate-800/70">
            <div class="max-w-3xl mx-auto px-3 py-2.5 flex items-center justify-between gap-2">
                // Brand
                <div class="flex items-center gap-2 shrink-0">
                    <span class="text-lg">"⚡"</span>
                    <div class="leading-tight">
                        <div class="flex items-center gap-1.5">
                            <span class="font-black text-sm tracking-tight text-white">"TASKIA"</span>
                            <span class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
                        </div>
                        <p class="text-[10px] text-slate-400 hidden sm:block">"Bienestar & Hábitos"</p>
                    </div>
                </div>

                // Reactive Dynamic Island Pill
                <div class="relative">
                    <button
                        type="button"
                        class="flex items-center gap-2 px-3 py-1.5 rounded-full bg-slate-900 border border-slate-700/80 hover:border-indigo-500/50 text-xs font-bold text-white shadow-lg active-bounce"
                        on:click=move |_| store.island_expanded.update(|v| *v = !*v)
                    >
                        {move || {
                            let all = store.habits.get();
                            let done = all.iter().filter(|h| h.today_log.as_ref().is_some_and(|l| l.completed)).count();
                            let emoji = active_coach.get().map_or_else(|| "🌿".to_owned(), |c| c.avatar_emoji);
                            view! {
                                <span class="text-emerald-400 tabular-nums">{format!("{done}/{}", all.len())}</span>
                                <span>{emoji}</span>
                            }
                        }}
                    </button>

                    <Show when=move || store.island_expanded.get()>
                        {move || {
                            let coach = active_coach.get();
                            let sla = store.metrics.get().map_or(85.0, |m| m.habits_meeting_sla_percent);
                            let ctx = reactive_coach_context(coach.as_ref(), &store.habits.get(), sla);
                            let bar_cls = if ctx.is_shield_mode {
                                "h-1.5 w-full bg-gradient-to-r from-amber-500 to-red-500"
                            } else {
                                "h-1.5 w-full bg-gradient-to-r from-indigo-500 via-emerald-400 to-teal-400"
                            };
                            view! {
                                <div class="absolute left-1/2 -translate-x-1/2 mt-2 w-72 sm:w-80 healthy-card rounded-2xl overflow-hidden shadow-2xl animate-island-enter z-50">
                                    <div class=bar_cls />
                                    <div class="p-4 space-y-3">
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="text-xs font-bold text-white">
                                                {coach.as_ref().map_or_else(|| "🌿 Coach Taskia".to_owned(), |c| format!("{} {}", c.avatar_emoji, c.name))}
                                            </span>
                                            <span class="theme-badge px-2 py-0.5 rounded-full text-[10px] font-black">
                                                {ctx.badge}
                                            </span>
                                        </div>
                                        <p class="text-xs text-slate-300 leading-relaxed">{ctx.message}</p>
                                        <div class="flex gap-2">
                                            <button
                                                type="button"
                                                class="flex-1 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                                                on:click=move |_| {
                                                    store.island_expanded.set(false);
                                                    store.active_modal.set(ActiveModal::FocusSession);
                                                }
                                            >
                                                {ctx.cta_label}
                                            </button>
                                            <button
                                                type="button"
                                                class="px-3 py-2 rounded-xl bg-slate-800 text-xs font-bold text-slate-300"
                                                on:click=move |_| store.island_expanded.set(false)
                                            >
                                                "✕"
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            }
                        }}
                    </Show>
                </div>

                // Right Quick Actions
                <div class="flex items-center gap-1.5 shrink-0">
                    <button
                        type="button"
                        title="SOS Calma"
                        class="px-2.5 py-1.5 rounded-xl bg-red-950/70 border border-red-700/60 text-red-300 text-xs font-bold active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::GroundingSos)
                    >
                        "🚨"
                    </button>
                    <button
                        type="button"
                        title="Sincronizar"
                        class="px-2.5 py-1.5 rounded-xl bg-slate-900 border border-slate-800 text-xs font-bold active-bounce"
                        on:click=move |_| store.refresh_all()
                    >
                        {move || if store.is_syncing.get() {
                            "🔄"
                        } else if store.is_online.get() {
                            "☁️"
                        } else {
                            "📴"
                        }}
                    </button>
                    <button
                        type="button"
                        class="px-2.5 py-1.5 rounded-xl bg-slate-900 border border-slate-700 text-xs font-bold text-white flex items-center gap-1 active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::UserProfile)
                    >
                        <span>
                            {move || store.current_user.get()
                                .and_then(|u| u.username.chars().next())
                                .map_or_else(|| "U".to_owned(), |c| c.to_uppercase().to_string())}
                        </span>
                        <span class="text-[10px] text-indigo-300 tabular-nums">
                            {move || format!("Nv.{}", skill_level.get())}
                        </span>
                    </button>
                </div>
            </div>
        </header>
    }
}
