use leptos::prelude::*;
use taskia_shared::sla::clean_habit_title;

use crate::state::AppStore;

#[component]
pub fn CalendarView() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let show_sla_info = RwSignal::new(false);

    view! {
        <div class="space-y-5 animate-view-enter pb-28">
            <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                <div class="healthy-card rounded-2xl p-4">
                    <p class="text-[11px] uppercase tracking-wider text-slate-400">"🔥 Racha"</p>
                    <p class="text-2xl font-black tabular-nums text-amber-400 mt-1">
                        {move || format!("{}d", store.streak.get().current)}
                    </p>
                    <p class="text-[11px] text-slate-400">
                        {move || format!("Récord: {}d", store.streak.get().best)}
                    </p>
                </div>
                <div class="healthy-card rounded-2xl p-4">
                    <p class="text-[11px] uppercase tracking-wider text-slate-400">"✅ Hoy"</p>
                    <p class="text-2xl font-black tabular-nums text-emerald-400 mt-1">
                        {move || {
                            let h = store.habits.get();
                            let done = h.iter().filter(|x| x.today_log.as_ref().is_some_and(|l| l.completed)).count();
                            format!("{done}/{}", h.len())
                        }}
                    </p>
                    <p class="text-[11px] text-slate-400">
                        {move || {
                            let pct = store.metrics.get().map_or(100.0, |m| m.today_compliance_percent);
                            format!("{pct:.0}% hoy")
                        }}
                    </p>
                </div>
                <div class="healthy-card rounded-2xl p-4">
                    <p class="text-[11px] uppercase tracking-wider text-slate-400">"📊 Salud SLA"</p>
                    <p class="text-2xl font-black tabular-nums text-indigo-400 mt-1">
                        {move || {
                            let pct = store.metrics.get().map_or(100.0, |m| m.habits_meeting_sla_percent);
                            format!("{pct:.0}%")
                        }}
                    </p>
                    <p class="text-[11px] text-slate-400">
                        {move || {
                            let healthy = store.metrics.get().map_or(0, |m| m.healthy_habits);
                            format!("{healthy} en meta")
                        }}
                    </p>
                </div>
                <div class="healthy-card rounded-2xl p-4">
                    <p class="text-[11px] uppercase tracking-wider text-slate-400">"🏆 Logros"</p>
                    <p class="text-2xl font-black tabular-nums text-violet-400 mt-1">
                        {move || {
                            let badges = store.badges.get();
                            let earned = badges.iter().filter(|b| b.unlocked).count();
                            format!("{earned}/{}", badges.len())
                        }}
                    </p>
                    <p class="text-[11px] text-slate-400">"Desbloqueados"</p>
                </div>
            </div>

            <div class="surface-depth rounded-2xl p-4">
                <button
                    type="button"
                    class="w-full flex items-center justify-between text-left text-xs font-bold text-slate-200"
                    on:click=move |_| show_sla_info.update(|v| *v = !*v)
                >
                    <span>"ℹ️ ¿Cómo funciona tu SLA? (Piso mínimo 85%)"</span>
                    <span>{move || if show_sla_info.get() { "▲" } else { "▼" }}</span>
                </button>
                <Show when=move || show_sla_info.get()>
                    <p class="mt-3 text-xs text-slate-400 leading-relaxed">
                        "En lugar del castigo binario de las rachas tradicionales, Taskia mide tu consistencia rodante de los últimos 7 días. Si cumples 6 de 7 días (85.7%) tu hábito permanece Saludable (🟢); si cae bajo tu umbral entra En Riesgo (🔴) para intervenir antes del abandono."
                    </p>
                </Show>
            </div>

            <div class="space-y-3">
                <h2 class="text-sm font-bold text-slate-200">"Matriz de Consistencia (Últimos 7 Días)"</h2>
                <For
                    each=move || store.habits.get()
                    key=|h| (h.id, h.compliance_summary.completed_last_7_days)
                    children=move |habit| {
                        let clean = clean_habit_title(&habit.title).to_owned();
                        let meets = habit.compliance_summary.meets_sla;
                        let rate = habit.compliance_summary.rate_percent;
                        let target = habit.sla_target_percent;
                        let history = habit.compliance_summary.history.clone();
                        view! {
                            <div class="healthy-card rounded-2xl p-4 flex flex-col gap-3">
                                <div class="flex items-center justify-between gap-2">
                                    <div>
                                        <p class="font-bold text-sm text-white">{clean}</p>
                                        <p class="text-[11px] text-slate-400">
                                            {format!("Meta SLA: {target}% • {}", habit.frequency_type)}
                                        </p>
                                    </div>
                                    <span class=if meets {
                                        "px-2.5 py-1 rounded-full text-xs font-bold bg-emerald-950/70 text-emerald-300 border border-emerald-700/50 tabular-nums"
                                    } else {
                                        "px-2.5 py-1 rounded-full text-xs font-bold bg-amber-950/70 text-amber-300 border border-amber-700/50 tabular-nums"
                                    }>
                                        {format!("{rate:.0}%")}
                                    </span>
                                </div>
                                <div class="grid grid-cols-7 gap-1.5">
                                    {history.into_iter().map(|day| {
                                        let initial: String = day.day_name.chars().take(1).collect();
                                        let cls = if day.completed {
                                            "rounded-xl py-2 text-center bg-emerald-500/20 border border-emerald-500/40 text-emerald-300 text-xs font-bold"
                                        } else {
                                            "rounded-xl py-2 text-center bg-slate-900/60 border border-slate-800 text-slate-500 text-xs"
                                        };
                                        let mark = if day.completed { "✓" } else { "·" };
                                        view! {
                                            <div class=cls title=day.date>
                                                <div class="text-[10px] opacity-75">{initial}</div>
                                                <div>{mark}</div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}
