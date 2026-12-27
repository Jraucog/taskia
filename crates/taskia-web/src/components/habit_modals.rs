use leptos::prelude::*;
use taskia_shared::domain::{FrequencyType, HabitType};
use taskia_shared::dto::{
    HabitDto, HabitPatchRequestDto, HabitWriteRequestDto, ProgramDto, ShareHabitRequestDto,
    SharePlanRequestDto,
};
use taskia_shared::skill_tree::calculate_skill_tree;
use taskia_shared::sla::{clean_habit_title, extract_plan_name, normalize_search_text};

use crate::state::{ActiveModal, AppStore};
use crate::{api, audio};

/// Create or Edit Habit Modal with presets, days-of-week selector, SLA slider, and sticky footer.
#[component]
pub fn HabitFormModal(editing: Option<HabitDto>, default_plan: Option<String>) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let edit_id = editing.as_ref().map(|h| h.id);

    let init_plan = editing
        .as_ref()
        .and_then(|h| extract_plan_name(&h.title).map(ToOwned::to_owned))
        .or(default_plan)
        .unwrap_or_default();
    let init_title = editing
        .as_ref()
        .map_or_default(|h| clean_habit_title(&h.title).to_owned());

    let plan_name = RwSignal::new(init_plan);
    let title = RwSignal::new(init_title);
    let description = RwSignal::new(
        editing
            .as_ref()
            .map_or_else(String::new, |h| h.description.clone()),
    );
    let estimated_minutes = RwSignal::new(editing.as_ref().map_or(10, |h| h.estimated_minutes));
    let reminder_time = RwSignal::new(
        editing
            .as_ref()
            .and_then(|h| h.reminder_time.clone())
            .unwrap_or_default(),
    );
    let habit_type = RwSignal::new(
        editing
            .as_ref()
            .map_or(HabitType::Boolean, |h| h.habit_type),
    );
    let target_value = RwSignal::new(editing.as_ref().map_or(1.0, |h| h.target_value));
    let unit = RwSignal::new(
        editing
            .as_ref()
            .map_or_else(String::new, |h| h.unit.clone()),
    );
    let frequency_type = RwSignal::new(
        editing
            .as_ref()
            .map_or(FrequencyType::Daily, |h| h.frequency_type),
    );
    let days_of_week = RwSignal::new(
        editing
            .as_ref()
            .map_or_else(|| "0,1,2,3,4,5,6".to_owned(), |h| h.days_of_week.clone()),
    );
    let sla_target = RwSignal::new(editing.as_ref().map_or(85, |h| h.sla_target_percent));
    let saving = RwSignal::new(false);

    let on_save = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let clean = title.get_untracked().trim().to_owned();
        if clean.is_empty() {
            return;
        }
        let p = plan_name.get_untracked().trim().to_owned();
        let full_title = if p.is_empty() {
            clean
        } else {
            format!("[{p}] {clean}")
        };
        let rem = {
            let r = reminder_time.get_untracked().trim().to_owned();
            if r.is_empty() { None } else { Some(r) }
        };
        let Some(token) = store.auth_token.get_untracked() else {
            return;
        };
        saving.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            let res = if let Some(id) = edit_id {
                let req = HabitPatchRequestDto {
                    title: Some(full_title),
                    description: Some(description.get_untracked()),
                    habit_type: Some(habit_type.get_untracked()),
                    target_value: Some(target_value.get_untracked()),
                    unit: Some(unit.get_untracked()),
                    estimated_minutes: Some(estimated_minutes.get_untracked()),
                    reminder_time: Some(rem),
                    frequency_type: Some(frequency_type.get_untracked()),
                    days_of_week: Some(days_of_week.get_untracked()),
                    sla_target_percent: Some(sla_target.get_untracked()),
                    ..Default::default()
                };
                api::patch_habit(&token, id, &req).await
            } else {
                let req = HabitWriteRequestDto {
                    title: full_title,
                    description: description.get_untracked(),
                    habit_type: habit_type.get_untracked(),
                    target_value: target_value.get_untracked(),
                    unit: unit.get_untracked(),
                    estimated_minutes: estimated_minutes.get_untracked(),
                    reminder_time: rem,
                    frequency_type: frequency_type.get_untracked(),
                    days_of_week: days_of_week.get_untracked(),
                    day_offset: None,
                    weekly_target: 7,
                    sla_target_percent: sla_target.get_untracked(),
                    active: true,
                };
                api::create_habit(&token, &req).await
            };
            match res {
                Ok(_) => {
                    audio::play_celebration_chime();
                    store.active_modal.set(ActiveModal::None);
                    store.notify("Hábito guardado.");
                    store.refresh_all();
                }
                Err(e) => store.notify(format!("Error: {e}")),
            }
            saving.set(false);
        });
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3">
            <form
                on:submit=on_save
                class="w-full max-w-lg healthy-card rounded-3xl overflow-hidden max-h-[90vh] flex flex-col animate-fade-in"
            >
                <div class="p-4 border-b border-slate-800 flex items-center justify-between sticky top-0 bg-slate-950/90">
                    <h3 class="font-black text-base text-white">
                        {if edit_id.is_some() { "✏️ Editar Hábito" } else { "⚡ Nuevo Hábito SLA" }}
                    </h3>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="p-4 overflow-y-auto space-y-3.5 text-xs">
                    <div>
                        <label class="font-semibold text-slate-300">"Plan / Carpeta (opcional)"</label>
                        <input
                            type="text"
                            placeholder="Ej. Entrenamiento TRX, Supermercado..."
                            class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2.5 text-white"
                            prop:value=move || plan_name.get()
                            on:input=move |ev| plan_name.set(event_target_value(&ev))
                        />
                    </div>
                    <div>
                        <label class="font-semibold text-slate-300">"Título del hábito *"</label>
                        <input
                            type="text"
                            required
                            placeholder="Ej. Sentadilla búlgara TRX"
                            class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2.5 text-white"
                            prop:value=move || title.get()
                            on:input=move |ev| title.set(event_target_value(&ev))
                        />
                    </div>
                    <div>
                        <label class="font-semibold text-slate-300">"Guía / Descripción"</label>
                        <textarea
                            rows="2"
                            class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-white"
                            prop:value=move || description.get()
                            on:input=move |ev| description.set(event_target_value(&ev))
                        />
                    </div>

                    <div class="grid grid-cols-2 gap-3">
                        <div>
                            <label class="font-semibold text-slate-300">"Tipo de medición"</label>
                            <select
                                class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2.5 text-white"
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    habit_type.set(HabitType::parse(&v).unwrap_or(HabitType::Boolean));
                                }
                            >
                                <option value="boolean" selected=move || habit_type.get() == HabitType::Boolean>"Sí / No"</option>
                                <option value="numeric" selected=move || habit_type.get() == HabitType::Numeric>"Numérico / Series"</option>
                            </select>
                        </div>
                        <div>
                            <label class="font-semibold text-slate-300">"Minutos estimados"</label>
                            <input
                                type="number"
                                min="1"
                                max="180"
                                class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2.5 text-white tabular-nums"
                                prop:value=move || estimated_minutes.get().to_string()
                                on:input=move |ev| {
                                    if let Ok(m) = event_target_value(&ev).parse::<i32>() {
                                        estimated_minutes.set(m);
                                    }
                                }
                            />
                        </div>
                    </div>

                    <Show when=move || habit_type.get() == HabitType::Numeric>
                        <div class="grid grid-cols-2 gap-3">
                            <div>
                                <label class="font-semibold text-slate-300">"Meta numérica"</label>
                                <input
                                    type="number"
                                    step="0.5"
                                    min="0.5"
                                    class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-white tabular-nums"
                                    prop:value=move || target_value.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            target_value.set(v);
                                        }
                                    }
                                />
                            </div>
                            <div>
                                <label class="font-semibold text-slate-300">"Unidad (series, min, L...)"</label>
                                <input
                                    type="text"
                                    class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-white"
                                    prop:value=move || unit.get()
                                    on:input=move |ev| unit.set(event_target_value(&ev))
                                />
                            </div>
                        </div>
                    </Show>

                    <div class="grid grid-cols-2 gap-3">
                        <div>
                            <label class="font-semibold text-slate-300">"Frecuencia"</label>
                            <select
                                class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-white"
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    frequency_type.set(FrequencyType::parse(&v).unwrap_or(FrequencyType::Daily));
                                }
                            >
                                <option value="daily" selected=move || frequency_type.get() == FrequencyType::Daily>"Todos los días"</option>
                                <option value="specific_days" selected=move || frequency_type.get() == FrequencyType::SpecificDays>"Días específicos"</option>
                            </select>
                        </div>
                        <div>
                            <label class="font-semibold text-slate-300">"Recordatorio (HH:MM)"</label>
                            <input
                                type="time"
                                class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-white"
                                prop:value=move || reminder_time.get()
                                on:input=move |ev| reminder_time.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <Show when=move || frequency_type.get() == FrequencyType::SpecificDays>
                        <div>
                            <label class="font-semibold text-slate-300">"Días (0=Lun .. 6=Dom)"</label>
                            <input
                                type="text"
                                placeholder="0,2,4"
                                class="w-full mt-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-white"
                                prop:value=move || days_of_week.get()
                                on:input=move |ev| days_of_week.set(event_target_value(&ev))
                            />
                        </div>
                    </Show>

                    <div>
                        <div class="flex justify-between">
                            <span class="font-semibold text-slate-300">"Umbral SLA 7 días"</span>
                            <span class="font-black text-emerald-400 tabular-nums">{move || format!("{}%", sla_target.get())}</span>
                        </div>
                        <input
                            type="range"
                            min="50"
                            max="100"
                            step="5"
                            class="w-full mt-1"
                            prop:value=move || sla_target.get().to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                    sla_target.set(v);
                                }
                            }
                        />
                    </div>
                </div>

                <div class="p-4 border-t border-slate-800 flex gap-2 sticky bottom-0 bg-slate-950/90">
                    <button
                        type="button"
                        class="flex-1 py-2.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-300"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "Cancelar"
                    </button>
                    <button
                        type="submit"
                        disabled=move || saving.get()
                        class="flex-1 py-2.5 rounded-xl theme-btn-primary text-xs font-bold disabled:opacity-50"
                    >
                        {move || if saving.get() { "Guardando..." } else { "💾 Guardar Hábito" }}
                    </button>
                </div>
            </form>
        </div>
    }
}

/// Habit Technical Execution Guide Modal with 4 metric tiles, coaching tip, rest timer, share/edit/delete.
#[component]
pub fn HabitDetailModal(habit: HabitDto) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let hid = habit.id;
    let clean = clean_habit_title(&habit.title).to_owned();
    let norm = normalize_search_text(&habit.title);
    let coaching_tip = if norm.contains("trx")
        || norm.contains("sentadilla")
        || norm.contains("fuerza")
    {
        "Tempo excéntrico controlado de 3-4 segundos en bajada para máxima hipertrofia funcional y protección tendinosa."
    } else if norm.contains("brian tracy") || norm.contains("10 meta") {
        "Escribe tus 10 metas a mano en papel, en presente, positivo y personal (3P) sin mirar las del día anterior."
    } else if norm.contains("respir") || norm.contains("suspiro") {
        "Exhalación más larga que inhalación para estimular el nervio vago y reducir cortisol en 90 segundos."
    } else if norm.contains("anki") || norm.contains("ingles") {
        "Pronuncia en voz alta (Shadowing) cada oración de contexto antes de calificar la tarjeta."
    } else if norm.contains("agua") || norm.contains("hidrat") {
        "Prioriza el 70% de tu hidratación antes de las 17:00 para no fragmentar el sueño profundo."
    } else {
        "Mantén el piso mínimo de 5 minutos en días difíciles: proteger la consistencia SLA vence a la perfección."
    };

    let h_edit = habit.clone();
    let h_share = habit.clone();
    let h_breathe = habit.clone();
    let h_anki = habit.clone();
    let curr_val = habit.today_log.as_ref().map_or(0.0, |l| l.value);
    let is_series = habit.unit.eq_ignore_ascii_case("series");

    let on_delete = move |_| {
        let Some(token) = store.auth_token.get_untracked() else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            match api::delete_habit(&token, hid).await {
                Ok(()) => {
                    store.active_modal.set(ActiveModal::None);
                    store.notify("Hábito eliminado.");
                    store.refresh_all();
                }
                Err(e) => store.notify(format!("No se pudo eliminar: {e}")),
            }
        });
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card rounded-3xl p-5 space-y-4 max-h-[90vh] overflow-y-auto animate-fade-in">
                <div class="flex items-start justify-between gap-2">
                    <div>
                        <h3 class="text-base font-black text-white">{clean}</h3>
                        <p class="text-xs text-slate-400 mt-0.5">{habit.description.clone()}</p>
                    </div>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold shrink-0"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 text-center">
                    <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-2.5">
                        <p class="text-[10px] text-slate-400">"Estimado"</p>
                        <p class="text-sm font-black text-white tabular-nums">{format!("{} min", habit.estimated_minutes)}</p>
                    </div>
                    <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-2.5">
                        <p class="text-[10px] text-slate-400">"Meta"</p>
                        <p class="text-sm font-black text-white tabular-nums">{format!("{} {}", habit.target_value, habit.unit)}</p>
                    </div>
                    <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-2.5">
                        <p class="text-[10px] text-slate-400">"Hoy"</p>
                        <p class="text-sm font-black text-emerald-400 tabular-nums">{format!("{curr_val:.1}")}</p>
                    </div>
                    <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-2.5">
                        <p class="text-[10px] text-slate-400">"SLA 7D"</p>
                        <p class="text-sm font-black text-indigo-400 tabular-nums">{format!("{:.0}%", habit.compliance_summary.rate_percent)}</p>
                    </div>
                </div>

                <div class="rounded-2xl bg-indigo-950/40 border border-indigo-700/40 p-3.5 text-xs text-indigo-200 leading-relaxed">
                    <p class="font-bold mb-1">"🎯 Nota Técnica de Ejecución"</p>
                    <p>{coaching_tip}</p>
                </div>

                {is_series.then(|| view! {
                    <div class="flex gap-2">
                        <button
                            type="button"
                            class="flex-1 py-2 rounded-xl bg-amber-950/60 border border-amber-700/50 text-amber-300 text-xs font-bold"
                            on:click=move |_| { store.start_rest_timer(45); store.active_modal.set(ActiveModal::None); }
                        >
                            "⏱️ Descanso 45s"
                        </button>
                        <button
                            type="button"
                            class="flex-1 py-2 rounded-xl bg-amber-950/60 border border-amber-700/50 text-amber-300 text-xs font-bold"
                            on:click=move |_| { store.start_rest_timer(60); store.active_modal.set(ActiveModal::None); }
                        >
                            "⏱️ Descanso 60s"
                        </button>
                    </div>
                })}

                <div class="flex flex-wrap gap-2">
                    {(norm.contains("respir") || norm.contains("suspiro")).then(|| view! {
                        <button
                            type="button"
                            class="px-3 py-2 rounded-xl bg-teal-950/70 border border-teal-700/50 text-teal-300 text-xs font-bold"
                            on:click=move |_| store.active_modal.set(ActiveModal::Breathing(Some(h_breathe.clone())))
                        >
                            "🫁 Abrir Guía Respiratoria"
                        </button>
                    })}
                    {(norm.contains("anki") || norm.contains("ingles")).then(|| view! {
                        <button
                            type="button"
                            class="px-3 py-2 rounded-xl bg-indigo-950/70 border border-indigo-700/50 text-indigo-300 text-xs font-bold"
                            on:click=move |_| store.active_modal.set(ActiveModal::Anki(Some(h_anki.clone())))
                        >
                            "🇬🇧 Abrir Anki SRS"
                        </button>
                    })}
                </div>

                <div class="flex items-center justify-between gap-2 pt-2 border-t border-slate-800">
                    <div class="flex gap-1.5">
                        <button
                            type="button"
                            class="px-3 py-2 rounded-xl bg-slate-800 text-xs font-bold text-slate-200"
                            on:click=move |_| store.active_modal.set(ActiveModal::ShareHabit(h_share.clone()))
                        >
                            "👥"
                        </button>
                        <button
                            type="button"
                            class="px-3 py-2 rounded-xl bg-slate-800 text-xs font-bold text-slate-200"
                            on:click=move |_| store.active_modal.set(ActiveModal::HabitForm(Some(h_edit.clone()), None))
                        >
                            "✏️"
                        </button>
                        <button
                            type="button"
                            class="px-3 py-2 rounded-xl bg-red-950/70 text-xs font-bold text-red-300"
                            on:click=on_delete
                        >
                            "🗑️"
                        </button>
                    </div>
                    <button
                        type="button"
                        class="px-4 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                        on:click=move |_| {
                            store.toggle_habit_optimistic(hid, None);
                            store.active_modal.set(ActiveModal::None);
                        }
                    >
                        "✅ Marcar Cumplido"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Brian Tracy 21-Day Notebook Control Confirmation Modal.
#[component]
pub fn BrianTracyConfirmModal(habit: HabitDto) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let hid = habit.id;
    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/85 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card rounded-3xl p-6 space-y-4 border border-amber-500/40 animate-fade-in">
                <div class="text-3xl text-center">"✍️"</div>
                <h3 class="text-base font-black text-white text-center">"Control Estricto — Reto Brian Tracy 21D"</h3>
                <p class="text-xs text-slate-300 text-center leading-relaxed">
                    "¿Escribiste hoy tus 10 metas a mano en tu cuaderno, de memoria y en Fórmula 3P (Presente, Positivo, Personal) sin mirar el día anterior?"
                </p>
                <button
                    type="button"
                    class="w-full py-2 rounded-xl bg-amber-950/60 border border-amber-700/50 text-amber-300 text-xs font-bold"
                    on:click=move |_| store.active_modal.set(ActiveModal::GoalsReference)
                >
                    "📖 Consultar mis 10 Metas Oficiales"
                </button>
                <div class="flex gap-2">
                    <button
                        type="button"
                        class="flex-1 py-2.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-300"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "Aún no"
                    </button>
                    <button
                        type="button"
                        class="flex-1 py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                        on:click=move |_| {
                            store.toggle_habit_optimistic(hid, None);
                            store.active_modal.set(ActiveModal::None);
                        }
                    >
                        "✅ Sí, cumplí el ritual"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Program Preview Modal with numbered task list & direct enroll button.
#[component]
pub fn ProgramPreviewModal(program: ProgramDto) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let enroll_prog = program.clone();
    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-lg healthy-card rounded-3xl overflow-hidden max-h-[88vh] flex flex-col animate-fade-in">
                <div class="p-4 border-b border-slate-800 flex items-start justify-between gap-2">
                    <div>
                        <span class="theme-badge px-2 py-0.5 rounded-full text-[10px] font-bold">{program.category.clone()}</span>
                        <h3 class="text-base font-black text-white mt-1">{program.title.clone()}</h3>
                    </div>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>
                <div class="p-4 overflow-y-auto space-y-2">
                    <p class="text-xs text-slate-400 mb-2">{program.description.clone()}</p>
                    {program.items.into_iter().enumerate().map(|(i, it)| view! {
                        <div class="rounded-xl bg-slate-950/70 border border-slate-800 p-3 flex items-center justify-between gap-2 text-xs">
                            <div>
                                <p class="font-bold text-white">{format!("{}. {}", i + 1, it.title)}</p>
                                <p class="text-[11px] text-slate-400">{it.description}</p>
                            </div>
                            <span class="text-[11px] text-indigo-300 font-bold shrink-0 tabular-nums">
                                {format!("{} min", it.estimated_minutes)}
                            </span>
                        </div>
                    }).collect_view()}
                </div>
                <div class="p-4 border-t border-slate-800 flex gap-2">
                    <button
                        type="button"
                        class="flex-1 py-2.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-300"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "Cerrar"
                    </button>
                    <button
                        type="button"
                        class="flex-1 py-2.5 rounded-xl theme-btn-primary text-xs font-bold"
                        on:click=move |_| {
                            store.enroll_program_action(enroll_prog.clone());
                            store.active_modal.set(ActiveModal::None);
                        }
                    >
                        "⚡ Cargar & Usar Plantilla"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Share Single Habit or Entire Plan Modal.
#[component]
pub fn ShareModal(
    habit: Option<HabitDto>,
    plan_name: Option<String>,
    initial_shared: Vec<String>,
) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let target_user = RwSignal::new(String::new());
    let shared_list = RwSignal::new(initial_shared);
    let status_msg = RwSignal::new(Option::<String>::None);

    let title_lbl = if let Some(ref h) = habit {
        format!("Compartir Hábito: {}", clean_habit_title(&h.title))
    } else {
        format!("Compartir Plan: {}", plan_name.clone().unwrap_or_default())
    };

    let run_share = move |uname: String, action: &'static str| {
        let Some(token) = store.auth_token.get_untracked() else {
            return;
        };
        let habit_id = habit.as_ref().map(|h| h.id);
        let p_name = plan_name.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Some(hid) = habit_id {
                let req = ShareHabitRequestDto {
                    username: uname,
                    action: action.to_owned(),
                };
                match api::share_habit(&token, hid, &req).await {
                    Ok(res) => {
                        shared_list.set(res.shared_with);
                        status_msg.set(Some(res.message));
                        store.refresh_all();
                    }
                    Err(e) => status_msg.set(Some(e.to_string())),
                }
            } else if let Some(pn) = p_name {
                let req = SharePlanRequestDto {
                    plan_name: pn,
                    username: uname,
                    action: action.to_owned(),
                };
                match api::share_plan(&token, &req).await {
                    Ok(res) => {
                        shared_list.set(res.shared_with);
                        status_msg.set(Some(res.message));
                        store.refresh_all();
                    }
                    Err(e) => status_msg.set(Some(e.to_string())),
                }
            }
        });
    };

    let run_add = run_share.clone();
    let run_remove = run_share;

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card share-modal-card rounded-3xl p-5 space-y-4 animate-fade-in">
                <div class="flex items-center justify-between gap-2">
                    <h3 class="text-sm font-black text-white truncate">{title_lbl}</h3>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="flex gap-2">
                    <input
                        type="text"
                        placeholder="Usuario o email colaborador..."
                        class="flex-1 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                        prop:value=move || target_user.get()
                        on:input=move |ev| target_user.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        class="px-4 py-2 rounded-xl theme-btn-primary text-xs font-bold"
                        on:click=move |_| {
                            let u = target_user.get_untracked().trim().to_owned();
                            if !u.is_empty() {
                                run_add(u, "add");
                                target_user.set(String::new());
                            }
                        }
                    >
                        "Agregar"
                    </button>
                </div>

                <Show when=move || status_msg.get().is_some()>
                    <p class="text-xs text-emerald-300">{move || status_msg.get().unwrap_or_default()}</p>
                </Show>

                <div class="space-y-1.5">
                    <p class="text-[11px] text-slate-400 font-semibold">"Participantes actuales:"</p>
                    <div class="flex flex-wrap gap-1.5">
                        {move || shared_list.get().into_iter().map(|u| {
                            let u_rem = u.clone();
                            let rm = run_remove.clone();
                            view! {
                                <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-indigo-950/70 border border-indigo-700/50 text-xs text-indigo-200">
                                    {format!("@{u}")}
                                    <button
                                        type="button"
                                        class="text-red-400 font-bold"
                                        on:click=move |_| rm(u_rem.clone(), "remove")
                                    >
                                        "×"
                                    </button>
                                </span>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Shareable Taskia Mastery Snapshot Card Modal.
#[component]
pub fn ShareSnapshotModal() -> impl IntoView {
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
    let streak = store.streak.get_untracked().current;
    let share_text = format!(
        "⚡ TASKIA Mastery — Nv.{} {} | 🔥 {} días racha | 📊 {:.0}% SLA | ⭐ {} XP",
        profile.level, profile.rank_title, streak, sla, profile.total_xp
    );

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/85 backdrop-blur-sm flex items-center justify-center p-3">
            <div class="w-full max-w-md healthy-card mastery-modal-card rounded-3xl p-6 space-y-5 text-center animate-fade-in">
                <div class="flex justify-between items-center">
                    <span class="theme-badge px-2.5 py-1 rounded-full text-[10px] font-black">"TASKIA MASTERY CARD"</span>
                    <button
                        type="button"
                        class="w-8 h-8 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>
                <div class="space-y-1">
                    <p class="text-4xl font-black text-indigo-400 tabular-nums">{format!("Nv. {}", profile.level)}</p>
                    <h3 class="text-lg font-black text-white">{profile.rank_title}</h3>
                    <p class="text-xs text-slate-400">{format!("{} XP totales", profile.total_xp)}</p>
                </div>
                <div class="grid grid-cols-2 gap-3">
                    <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3">
                        <p class="text-[11px] text-slate-400">"Racha"</p>
                        <p class="text-xl font-black text-amber-400 tabular-nums">{format!("{streak} días")}</p>
                    </div>
                    <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3">
                        <p class="text-[11px] text-slate-400">"Salud SLA"</p>
                        <p class="text-xl font-black text-emerald-400 tabular-nums">{format!("{sla:.0}%")}</p>
                    </div>
                </div>
                <button
                    type="button"
                    class="w-full py-3 rounded-xl theme-btn-primary text-xs font-bold"
                    on:click=move |_| {
                        audio::copy_to_clipboard(&share_text);
                        store.notify("Resumen Mastery copiado al portapapeles.");
                    }
                >
                    "📋 Copiar Tarjeta Mastery"
                </button>
            </div>
        </div>
    }
}
