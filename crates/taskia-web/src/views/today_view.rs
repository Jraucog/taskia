use std::collections::BTreeMap;

use chrono::Timelike;
use leptos::prelude::*;
use taskia_shared::dto::HabitDto;
use taskia_shared::sla::{clean_habit_title, extract_plan_name, normalize_search_text};

use crate::state::{ActiveModal, AppStore, today_iso};

const QUOTES: [(&str, &str); 8] = [
    (
        "No te elevas al nivel de tus metas; caes al nivel de tus sistemas.",
        "James Clear",
    ),
    (
        "Escribe tus 10 metas a mano cada día y reprogramarás tu subconsciente.",
        "Brian Tracy",
    ),
    ("No nos falta tiempo, desperdiciamos demasiado.", "Séneca"),
    (
        "La disciplina es hacer lo que prometiste, mucho después de que el ánimo desapareció.",
        "David Goggins",
    ),
    (
        "La grandeza es la repetición obsesiva de los fundamentos.",
        "Kobe Bryant",
    ),
    ("Donde va el enfoque, fluye la energía.", "Tony Robbins"),
    (
        "La victoria sobre uno mismo es la mayor de todas las victorias.",
        "Platón",
    ),
    (
        "Un paso constante cada día construye resultados imparables.",
        "Confucio",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
    Pending,
    All,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    Checklist,
    Plans,
}

fn detect_contextual_modal(habit: &HabitDto) -> Option<(&'static str, ActiveModal)> {
    let norm = normalize_search_text(&habit.title);
    if ["respir", "suspiro", "coherencia", "4-7-8", "box"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Some(("🫁 Guiar", ActiveModal::Breathing(Some(habit.clone()))));
    }
    if ["anki", "flashcard", "ingles", "vocabulario"]
        .iter()
        .any(|kw| norm.contains(kw))
    {
        return Some(("🇬🇧 Practicar", ActiveModal::Anki(Some(habit.clone()))));
    }
    if [
        "ansiedad",
        "zen",
        "calma",
        "estres",
        "bubble",
        "grounding",
        "impulse",
    ]
    .iter()
    .any(|kw| norm.contains(kw))
    {
        let modal =
            if norm.contains("check-in") || norm.contains("checkin") || norm.contains("mood") {
                ActiveModal::AnxietyCheckIn
            } else if norm.contains("grounding") || norm.contains("5-4-3-2-1") {
                ActiveModal::GroundingSos
            } else if norm.contains("color") || norm.contains("gradiente") {
                ActiveModal::ColorHarmony
            } else if norm.contains("traz") || norm.contains("path") {
                ActiveModal::ZenPathTracing
            } else {
                ActiveModal::ZenBubblePop
            };
        return Some(("🧘 Aliviar", modal));
    }
    None
}

#[component]
pub fn TodayView() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let status_filter = RwSignal::new(StatusFilter::Pending);
    let view_mode = RwSignal::new(ViewMode::Checklist);
    let search_query = RwSignal::new(String::new());
    let quote_idx = RwSignal::new(0usize);

    let greeting = move || {
        let hour = chrono::Local::now().hour();
        if hour < 12 {
            "Buenos días"
        } else if hour < 19 {
            "Buenas tardes"
        } else {
            "Buenas noches"
        }
    };

    let filtered_habits = Memo::new(move |_| {
        let q = normalize_search_text(&search_query.get());
        let filt = status_filter.get();
        let selected_plan = store.selected_plan.get();

        store
            .habits
            .get()
            .into_iter()
            .filter(|h| {
                if let Some(ref plan) = selected_plan {
                    let h_plan = extract_plan_name(&h.title).unwrap_or("Hábitos Personales");
                    if h_plan != plan {
                        return false;
                    }
                }
                let done = h.today_log.as_ref().is_some_and(|l| l.completed);
                let passes_status = match filt {
                    StatusFilter::Pending => !done,
                    StatusFilter::Completed => done,
                    StatusFilter::All => true,
                };
                if !passes_status {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                normalize_search_text(&h.title).contains(&q)
                    || normalize_search_text(&h.description).contains(&q)
            })
            .collect::<Vec<_>>()
    });

    let trigger_habit_check = move |habit: HabitDto| {
        let done = habit.today_log.as_ref().is_some_and(|l| l.completed);
        let plan_norm = extract_plan_name(&habit.title).map_or_default(normalize_search_text);
        if !done
            && (plan_norm.contains("brian tracy")
                || normalize_search_text(&habit.title).contains("brian tracy"))
        {
            store
                .active_modal
                .set(ActiveModal::BrianTracyConfirm(habit));
        } else {
            store.toggle_habit_optimistic(habit.id, None);
        }
    };

    view! {
        <div class="space-y-5 animate-view-enter pb-28">
            // Active Inter-Set Rest Timer Banner
            <Show when=move || store.rest_timer_secs.get().is_some()>
                <div class="healthy-card rounded-2xl p-3.5 border border-amber-500/40 flex items-center justify-between">
                    <div class="flex items-center gap-2.5">
                        <span class="text-xl">"⏱️"</span>
                        <div>
                            <p class="text-xs font-bold text-amber-300">"Descanso Inter-Series"</p>
                            <p class="text-lg font-black tabular-nums text-white">
                                {move || format!("{}s", store.rest_timer_secs.get().unwrap_or(0))}
                            </p>
                        </div>
                    </div>
                    <button
                        type="button"
                        class="px-3 py-1.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-300"
                        on:click=move |_| store.rest_timer_secs.set(None)
                    >
                        "Omitir"
                    </button>
                </div>
            </Show>

            // Hero Sanctuary Card
            <div class="healthy-card rounded-3xl p-5 space-y-4">
                <div class="flex items-start justify-between gap-3">
                    <div>
                        <p class="text-xs text-slate-400">
                            {move || format!("{}, @{} • {}", greeting(), store.current_user.get().map_or_else(|| "atleta".to_owned(), |u| u.username), today_iso())}
                        </p>
                        <h1 class="text-xl font-black text-white mt-0.5">
                            {move || {
                                let all = store.habits.get();
                                let pending: Vec<&HabitDto> = all.iter().filter(|h| !h.today_log.as_ref().is_some_and(|l| l.completed)).collect();
                                let mins: i32 = pending.iter().map(|h| h.estimated_minutes.max(1)).sum();
                                if pending.is_empty() && !all.is_empty() {
                                    "¡Jornada Élite Completada! 🏆".to_owned()
                                } else {
                                    format!("{} pendientes • ~{} min", pending.len(), mins)
                                }
                            }}
                        </h1>
                    </div>
                    <button
                        type="button"
                        class="px-3 py-1.5 rounded-xl bg-indigo-950/60 border border-indigo-700/50 text-indigo-300 text-xs font-bold active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::SkillTree)
                    >
                        "🌳 Skill Tree"
                    </button>
                </div>

                // Daily Progress Bar
                {move || {
                    let all = store.habits.get();
                    let total = all.len();
                    let done = all.iter().filter(|h| h.today_log.as_ref().is_some_and(|l| l.completed)).count();
                    let pct = (done * 100).checked_div(total).unwrap_or(0);
                    view! {
                        <div class="space-y-1.5">
                            <div class="flex justify-between text-xs">
                                <span class="text-slate-400">"Progreso Diario"</span>
                                <span class="font-bold text-emerald-400 tabular-nums">{format!("{done}/{total} ({pct}%)")}</span>
                            </div>
                            <div class="h-2.5 rounded-full bg-slate-800/80 overflow-hidden">
                                <div class="h-full theme-progress-bar rounded-full transition-all duration-300" style=format!("width: {pct}%") />
                            </div>
                        </div>
                    }
                }}

                // 3 Quick Actions
                <div class="grid grid-cols-3 gap-2">
                    <button
                        type="button"
                        class="py-2.5 px-2 rounded-xl bg-slate-900/70 border border-slate-800 hover:border-emerald-500/40 text-xs font-bold text-slate-200 active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::FocusSession)
                    >
                        "🎯 Enfoque"
                    </button>
                    <button
                        type="button"
                        class="py-2.5 px-2 rounded-xl bg-slate-900/70 border border-slate-800 hover:border-indigo-500/40 text-xs font-bold text-slate-200 active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::Anki(None))
                    >
                        "🇬🇧 Anki SRS"
                    </button>
                    <button
                        type="button"
                        class="py-2.5 px-2 rounded-xl theme-btn-primary text-xs font-bold active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::HabitForm(None, store.selected_plan.get_untracked()))
                    >
                        "+ Hábito"
                    </button>
                </div>

                // Tappable Rotating Quote Bar
                <button
                    type="button"
                    class="w-full text-left rounded-2xl bg-slate-950/60 border border-slate-800/80 px-3.5 py-2.5 text-xs text-slate-300 hover:border-indigo-500/40 transition"
                    on:click=move |_| quote_idx.update(|i| *i = (*i + 1) % QUOTES.len())
                >
                    {move || {
                        let (q, author) = QUOTES[quote_idx.get() % QUOTES.len()];
                        format!("“{q}” — {author}")
                    }}
                </button>
            </div>

            // Drill-down Plan Breadcrumb Banner
            <Show when=move || store.selected_plan.get().is_some()>
                {move || {
                    let plan_name = store.selected_plan.get().unwrap_or_default();
                    let plan_for_share = plan_name.clone();
                    let plan_for_add = plan_name.clone();
                    let is_tracy = normalize_search_text(&plan_name).contains("brian tracy");
                    let plan_habits: Vec<HabitDto> = store
                        .habits
                        .get()
                        .into_iter()
                        .filter(|h| extract_plan_name(&h.title).unwrap_or("Hábitos Personales") == plan_name)
                        .collect();
                    let shared_users: Vec<String> = plan_habits
                        .iter()
                        .flat_map(|h| h.shared_with_usernames.clone())
                        .collect();

                    view! {
                        <div class="surface-depth rounded-2xl p-4 space-y-3">
                            <div class="flex items-center justify-between gap-2 flex-wrap">
                                <button
                                    type="button"
                                    class="text-xs font-bold text-indigo-400 hover:underline"
                                    on:click=move |_| store.selected_plan.set(None)
                                >
                                    "← Todos los Planes"
                                </button>
                                <div class="flex gap-2">
                                    <button
                                        type="button"
                                        class="px-3 py-1.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-200"
                                        on:click=move |_| store.active_modal.set(ActiveModal::SharePlan(plan_for_share.clone(), shared_users.clone()))
                                    >
                                        "👥 Compartir Plan"
                                    </button>
                                    <button
                                        type="button"
                                        class="px-3 py-1.5 rounded-xl theme-btn-primary text-xs font-bold"
                                        on:click=move |_| store.active_modal.set(ActiveModal::HabitForm(None, Some(plan_for_add.clone())))
                                    >
                                        "+ Tarea"
                                    </button>
                                </div>
                            </div>
                            <h2 class="text-base font-black text-white">{plan_name}</h2>
                            <Show when=move || is_tracy>
                                <div class="rounded-xl bg-amber-950/50 border border-amber-700/50 p-3 flex items-center justify-between gap-2">
                                    <p class="text-xs text-amber-200">"Reto 21 Días estricto: si fallas 1 día, reinicia a 0."</p>
                                    <button
                                        type="button"
                                        class="px-3 py-1.5 rounded-lg bg-amber-500 text-slate-950 text-xs font-bold shrink-0"
                                        on:click=move |_| store.active_modal.set(ActiveModal::GoalsReference)
                                    >
                                        "Ver 10 Metas"
                                    </button>
                                </div>
                            </Show>
                        </div>
                    }
                }}
            </Show>

            // Filter & View Mode Controls
            <div class="flex flex-col sm:flex-row gap-2.5 items-stretch sm:items-center justify-between">
                <div class="flex gap-1.5 bg-slate-900/70 p-1 rounded-xl border border-slate-800">
                    <button
                        type="button"
                        class=move || if status_filter.get() == StatusFilter::Pending {
                            "flex-1 px-3 py-1.5 rounded-lg text-xs font-bold theme-btn-primary"
                        } else {
                            "flex-1 px-3 py-1.5 rounded-lg text-xs font-semibold text-slate-400"
                        }
                        on:click=move |_| status_filter.set(StatusFilter::Pending)
                    >
                        "Pendientes"
                    </button>
                    <button
                        type="button"
                        class=move || if status_filter.get() == StatusFilter::All {
                            "flex-1 px-3 py-1.5 rounded-lg text-xs font-bold theme-btn-primary"
                        } else {
                            "flex-1 px-3 py-1.5 rounded-lg text-xs font-semibold text-slate-400"
                        }
                        on:click=move |_| status_filter.set(StatusFilter::All)
                    >
                        "Todos"
                    </button>
                    <button
                        type="button"
                        class=move || if status_filter.get() == StatusFilter::Completed {
                            "flex-1 px-3 py-1.5 rounded-lg text-xs font-bold theme-btn-primary"
                        } else {
                            "flex-1 px-3 py-1.5 rounded-lg text-xs font-semibold text-slate-400"
                        }
                        on:click=move |_| status_filter.set(StatusFilter::Completed)
                    >
                        "Completados"
                    </button>
                </div>

                <div class="flex gap-2">
                    <input
                        type="search"
                        placeholder="Filtrar hábitos..."
                        class="flex-1 rounded-xl bg-slate-950 border border-slate-800 px-3 py-1.5 text-xs text-white focus:outline-none focus:border-indigo-500"
                        prop:value=move || search_query.get()
                        on:input=move |ev| search_query.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        class="px-3 py-1.5 rounded-xl bg-slate-900 border border-slate-800 text-xs font-bold text-slate-300"
                        on:click=move |_| view_mode.update(|m| *m = match *m {
                            ViewMode::Checklist => ViewMode::Plans,
                            ViewMode::Plans => ViewMode::Checklist,
                        })
                    >
                        {move || match view_mode.get() {
                            ViewMode::Checklist => "📁 Planes",
                            ViewMode::Plans => "☑️ Lista",
                        }}
                    </button>
                </div>
            </div>

            // Plans Folder View
            <Show when=move || view_mode.get() == ViewMode::Plans && store.selected_plan.get().is_none()>
                {move || {
                    let mut grouped: BTreeMap<String, Vec<HabitDto>> = BTreeMap::new();
                    for h in store.habits.get() {
                        let key = extract_plan_name(&h.title)
                            .unwrap_or("Hábitos Personales")
                            .to_owned();
                        grouped.entry(key).or_default().push(h);
                    }
                    view! {
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            {grouped.into_iter().map(|(plan_name, items)| {
                                let total = items.len();
                                let done = items.iter().filter(|h| h.today_log.as_ref().is_some_and(|l| l.completed)).count();
                                let pct = (done * 100).checked_div(total).unwrap_or(0);
                                let shared = items.iter().any(|h| h.is_shared);
                                let click_plan = plan_name.clone();
                                view! {
                                    <button
                                        type="button"
                                        class="healthy-card healthy-card-interactive rounded-2xl p-4 text-left space-y-2.5"
                                        on:click=move |_| {
                                            store.selected_plan.set(Some(click_plan.clone()));
                                            view_mode.set(ViewMode::Checklist);
                                            status_filter.set(StatusFilter::All);
                                        }
                                    >
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="font-extrabold text-sm text-white truncate">{plan_name}</span>
                                            {shared.then(|| view! {
                                                <span class="text-[10px] px-2 py-0.5 rounded-full bg-indigo-950 text-indigo-300 border border-indigo-700/40">"👥"</span>
                                            })}
                                        </div>
                                        <div class="flex justify-between text-xs text-slate-400 tabular-nums">
                                            <span>{format!("{done}/{total} hoy")}</span>
                                            <span>{format!("{pct}%")}</span>
                                        </div>
                                        <div class="h-2 rounded-full bg-slate-800 overflow-hidden">
                                            <div class="h-full theme-progress-bar rounded-full" style=format!("width: {pct}%") />
                                        </div>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }
                }}
            </Show>

            // Checklist View
            <Show when=move || view_mode.get() == ViewMode::Checklist || store.selected_plan.get().is_some()>
                {move || {
                    let list = filtered_habits.get();
                    if list.is_empty() {
                        let all_count = store.habits.get().len();
                        if status_filter.get() == StatusFilter::Pending && all_count > 0 {
                            return view! {
                                <div class="healthy-card rounded-3xl p-8 text-center space-y-3 border border-emerald-500/40">
                                    <div class="text-4xl">"🏆"</div>
                                    <h3 class="text-lg font-black text-white">"¡Día Perfecto 100% Completado!"</h3>
                                    <p class="text-xs text-slate-400">
                                        {format!("Todas tus {all_count} tareas del día están cumplidas. Racha actual: {} días.", store.streak.get().current)}
                                    </p>
                                </div>
                            }.into_any();
                        }
                        return view! {
                            <div class="surface-depth rounded-3xl p-8 text-center space-y-3">
                                <p class="text-sm font-bold text-slate-300">"No hay hábitos para este filtro."</p>
                                <button
                                    type="button"
                                    class="px-4 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                                    on:click=move |_| store.active_modal.set(ActiveModal::HabitForm(None, None))
                                >
                                    "+ Crear tu primer hábito"
                                </button>
                            </div>
                        }.into_any();
                    }

                    view! {
                        <div class="space-y-3">
                            {list.into_iter().map(|habit| {
                                let done = habit.today_log.as_ref().is_some_and(|l| l.completed);
                                let curr_val = habit.today_log.as_ref().map_or(0.0, |l| l.value);
                                let is_num = AppStore::is_numeric_habit(&habit);
                                let plan_badge = extract_plan_name(&habit.title).map(ToOwned::to_owned);
                                let clean = clean_habit_title(&habit.title).to_owned();
                                let ctx_btn = detect_contextual_modal(&habit);
                                let h_check = habit.clone();
                                let h_detail = habit.clone();
                                let h_id = habit.id;
                                let meets = habit.compliance_summary.meets_sla;
                                let rate = habit.compliance_summary.rate_percent;

                                view! {
                                    <div class=if done {
                                        "healthy-card rounded-2xl p-4 border-emerald-500/35 opacity-85 transition"
                                    } else {
                                        "healthy-card healthy-card-interactive rounded-2xl p-4 transition"
                                    }>
                                        <div class="flex items-start justify-between gap-3">
                                            <div class="flex items-start gap-3 min-w-0 flex-1">
                                                <button
                                                    type="button"
                                                    class=if done {
                                                        "mt-0.5 w-7 h-7 rounded-xl bg-emerald-500 text-slate-950 font-black flex items-center justify-center shrink-0 animate-check-pop"
                                                    } else {
                                                        "mt-0.5 w-7 h-7 rounded-xl border-2 border-slate-600 hover:border-emerald-400 shrink-0"
                                                    }
                                                    on:click=move |_| trigger_habit_check(h_check.clone())
                                                >
                                                    {if done { "✓" } else { "" }}
                                                </button>
                                                <div
                                                    class="min-w-0 flex-1 cursor-pointer"
                                                    on:click=move |_| store.active_modal.set(ActiveModal::HabitDetail(h_detail.clone()))
                                                >
                                                    <div class="flex flex-wrap items-center gap-1.5 mb-1">
                                                        {plan_badge.map(|pb| view! {
                                                            <span class="theme-badge px-2 py-0.5 rounded-md text-[10px] font-bold">{pb}</span>
                                                        })}
                                                        <span class=if meets {
                                                            "px-2 py-0.5 rounded-md text-[10px] font-bold bg-emerald-950/70 text-emerald-300 tabular-nums"
                                                        } else {
                                                            "px-2 py-0.5 rounded-md text-[10px] font-bold bg-red-950/70 text-red-300 tabular-nums"
                                                        }>
                                                            {format!("SLA {rate:.0}%")}
                                                        </span>
                                                        {habit.is_shared.then(|| view! {
                                                            <span class="px-2 py-0.5 rounded-md text-[10px] bg-indigo-950/70 text-indigo-300">"👥"</span>
                                                        })}
                                                    </div>
                                                    <p class=if done {
                                                        "text-sm font-bold text-slate-400 line-through"
                                                    } else {
                                                        "text-sm font-bold text-white"
                                                    }>
                                                        {clean}
                                                    </p>
                                                    <p class="text-[11px] text-slate-400 mt-0.5">
                                                        {format!("⏱️ {} min", habit.estimated_minutes)}
                                                        {if habit.unit.is_empty() {
                                                            String::new()
                                                        } else {
                                                            format!(" • Meta: {} {}", habit.target_value, habit.unit)
                                                        }}
                                                    </p>
                                                </div>
                                            </div>

                                            <div class="flex flex-col items-end gap-1.5 shrink-0">
                                                {is_num.then(|| view! {
                                                    <div class="flex items-center gap-1 bg-slate-950/80 border border-slate-800 rounded-xl p-1">
                                                        <button
                                                            type="button"
                                                            class="w-7 h-7 rounded-lg bg-slate-800 hover:bg-slate-700 text-xs font-black text-white"
                                                            on:click=move |_| store.toggle_habit_optimistic(h_id, Some(-1.0))
                                                        >
                                                            "−"
                                                        </button>
                                                        <span class="px-1.5 text-xs font-bold tabular-nums text-white">
                                                            {format!("{curr_val:.0}/{:.0}", habit.target_value)}
                                                        </span>
                                                        <button
                                                            type="button"
                                                            class="w-7 h-7 rounded-lg theme-btn-primary text-xs font-black"
                                                            on:click=move |_| store.toggle_habit_optimistic(h_id, Some(1.0))
                                                        >
                                                            "+"
                                                        </button>
                                                    </div>
                                                })}
                                                {ctx_btn.map(|(label, modal)| view! {
                                                    <button
                                                        type="button"
                                                        class="px-2.5 py-1 rounded-lg bg-teal-950/70 border border-teal-700/50 text-teal-300 text-[11px] font-bold active-bounce"
                                                        on:click=move |_| store.active_modal.set(modal.clone())
                                                    >
                                                        {label}
                                                    </button>
                                                })}
                                            </div>
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </Show>
        </div>
    }
}
