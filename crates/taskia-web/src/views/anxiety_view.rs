use leptos::prelude::*;
use taskia_shared::anxiety::{AssessmentKind, compute_sla_anxiety_correlation};

use crate::state::{ActiveModal, AppStore, today_iso};

#[component]
pub fn AnxietyView() -> impl IntoView {
    let store = expect_context::<AppStore>();

    let correlation = Memo::new(move |_| {
        compute_sla_anxiety_correlation(&store.anxiety_logs.get(), &store.habits.get())
    });

    view! {
        <div class="space-y-5 animate-view-enter pb-28">
            // Hero SOS Card
            <div class="healthy-card rounded-3xl p-5 border border-teal-500/30 space-y-4">
                <div class="flex items-start justify-between gap-3">
                    <div>
                        <span class="px-2.5 py-0.5 rounded-full text-[10px] font-bold bg-teal-950/80 text-teal-300 border border-teal-700/50">
                            "PROTOCOLO IMPULSE • NEURO-CALM"
                        </span>
                        <h2 class="text-lg font-black text-white mt-1.5">
                            "🧠 Salud Mental & Regulación Vagal"
                        </h2>
                        <p class="text-xs text-slate-400">
                            "Evaluación clínica GAD-7/Burnout, juegos Zen anti-rumia y rescate somático SOS."
                        </p>
                    </div>
                    <button
                        type="button"
                        class="px-4 py-2.5 rounded-2xl bg-red-600 hover:bg-red-500 text-white text-xs font-black shrink-0 shadow-lg active-bounce"
                        on:click=move |_| store.active_modal.set(ActiveModal::GroundingSos)
                    >
                        "🚨 SOS Pánico"
                    </button>
                </div>

                <div class="grid grid-cols-2 gap-3">
                    <button
                        type="button"
                        class="rounded-2xl bg-slate-950/70 border border-slate-800 hover:border-teal-500/40 p-3.5 text-left transition"
                        on:click=move |_| store.active_modal.set(ActiveModal::AnxietyCheckIn)
                    >
                        <p class="text-[11px] text-slate-400">"Check-in Diario"</p>
                        <p class="text-xl font-black tabular-nums text-teal-300 mt-1">
                            {move || {
                                let today = today_iso();
                                store.anxiety_logs.get()
                                    .into_iter()
                                    .find(|l| l.date == today)
                                    .map_or_else(|| "Registrar".to_owned(), |l| format!("{}/10", l.score))
                            }}
                        </p>
                    </button>

                    <button
                        type="button"
                        class="rounded-2xl bg-slate-950/70 border border-slate-800 hover:border-indigo-500/40 p-3.5 text-left transition"
                        on:click=move |_| store.active_modal.set(ActiveModal::AnxietyAssessment)
                    >
                        <p class="text-[11px] text-slate-400">"Último Test Clínico"</p>
                        <p class="text-xl font-black tabular-nums text-indigo-300 mt-1">
                            {move || {
                                store.anxiety_assessments.get()
                                    .first()
                                    .map_or_else(
                                        || "Iniciar GAD-7".to_owned(),
                                        |a| format!("{} pts ({})", a.raw_score, match a.kind {
                                            AssessmentKind::AnxietyGad7 => "GAD-7",
                                            AssessmentKind::MentalBurnout => "Burnout",
                                        }),
                                    )
                            }}
                        </p>
                    </button>
                </div>
            </div>

            // SLA-vs-Anxiety Correlation Card
            <div class="surface-depth rounded-3xl p-5 space-y-2">
                <div class="flex items-center justify-between">
                    <h3 class="text-xs font-bold uppercase tracking-wider text-teal-300">
                        "📈 Correlación Hábitos SLA vs Ansiedad"
                    </h3>
                    {move || correlation.get().relief_percent.map(|relief| view! {
                        <span class="px-2.5 py-0.5 rounded-full text-xs font-black bg-emerald-950/80 text-emerald-300 border border-emerald-700/50">
                            {format!("-{relief}% Alivio")}
                        </span>
                    })}
                </div>
                {move || {
                    let c = correlation.get();
                    if c.has_enough_data {
                        view! {
                            <div class="grid grid-cols-2 gap-3 pt-1">
                                <div class="rounded-xl bg-emerald-950/40 border border-emerald-800/40 p-3">
                                    <p class="text-[11px] text-emerald-300">"Días SLA Alto (≥60%)"</p>
                                    <p class="text-lg font-black text-white tabular-nums">
                                        {format!("{:.1}/10", c.high_sla_avg_anxiety.unwrap_or(0.0))}
                                    </p>
                                </div>
                                <div class="rounded-xl bg-amber-950/40 border border-amber-800/40 p-3">
                                    <p class="text-[11px] text-amber-300">"Días SLA Bajo (<60%)"</p>
                                    <p class="text-lg font-black text-white tabular-nums">
                                        {format!("{:.1}/10", c.low_sla_avg_anxiety.unwrap_or(0.0))}
                                    </p>
                                </div>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <p class="text-xs text-slate-400">
                                "Registra tu Check-in Diario de ansiedad durante algunos días para cruzar tus niveles de calma con tu cumplimiento SLA."
                            </p>
                        }.into_any()
                    }
                }}
            </div>

            // 3 Impulse Zen Games
            <div class="space-y-2.5">
                <h3 class="text-sm font-bold text-slate-200">"🎮 Juegos Zen Anti-Rumia"</h3>
                <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                    <button
                        type="button"
                        class="healthy-card healthy-card-interactive rounded-2xl p-4 text-left space-y-1.5"
                        on:click=move |_| store.active_modal.set(ActiveModal::ZenBubblePop)
                    >
                        <div class="text-2xl">"🫧"</div>
                        <p class="font-bold text-sm text-white">"Zen Bubble Pop"</p>
                        <p class="text-[11px] text-slate-400">"Afirmaciones + escala pentatónica Solfeggio."</p>
                    </button>
                    <button
                        type="button"
                        class="healthy-card healthy-card-interactive rounded-2xl p-4 text-left space-y-1.5"
                        on:click=move |_| store.active_modal.set(ActiveModal::ColorHarmony)
                    >
                        <div class="text-2xl">"🎨"</div>
                        <p class="font-bold text-sm text-white">"Color Harmony"</p>
                        <p class="text-[11px] text-slate-400">"Ordena gradientes cromáticos para calmar el córtex."</p>
                    </button>
                    <button
                        type="button"
                        class="healthy-card healthy-card-interactive rounded-2xl p-4 text-left space-y-1.5"
                        on:click=move |_| store.active_modal.set(ActiveModal::ZenPathTracing)
                    >
                        <div class="text-2xl">"∞"</div>
                        <p class="font-bold text-sm text-white">"Trazado Zen ∞"</p>
                        <p class="text-[11px] text-slate-400">"Lemniscata interactiva + tono 432Hz modulado."</p>
                    </button>
                </div>
            </div>

            // 2 Somatic Tools
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                <button
                    type="button"
                    class="surface-depth surface-interactive rounded-2xl p-4 text-left flex items-center gap-3"
                    on:click=move |_| store.active_modal.set(ActiveModal::GroundingSos)
                >
                    <span class="text-2xl">"🖐️"</span>
                    <div>
                        <p class="font-bold text-sm text-white">"Aterrizaje 5-4-3-2-1"</p>
                        <p class="text-[11px] text-slate-400">"Protocolo somático inmediato + reencuadre."</p>
                    </div>
                </button>
                <button
                    type="button"
                    class="surface-depth surface-interactive rounded-2xl p-4 text-left flex items-center gap-3"
                    on:click=move |_| store.active_modal.set(ActiveModal::Breathing(None))
                >
                    <span class="text-2xl">"🫁"</span>
                    <div>
                        <p class="font-bold text-sm text-white">"Respiración Táctica 528Hz"</p>
                        <p class="text-[11px] text-slate-400">"Box 4-4-4-4, Suspiro Fisiológico o 4-7-8."</p>
                    </div>
                </button>
            </div>

            // Recent Logs
            <Show when=move || !store.anxiety_logs.get().is_empty()>
                <div class="healthy-card rounded-3xl p-4 space-y-2.5">
                    <h3 class="text-xs font-bold uppercase tracking-wider text-slate-400">
                        "Historial Reciente de Calma"
                    </h3>
                    {move || store.anxiety_logs.get().into_iter().take(7).map(|log| {
                        let badge_cls = if log.score <= 3 {
                            "bg-emerald-950/80 text-emerald-300 border-emerald-700/50"
                        } else if log.score <= 6 {
                            "bg-amber-950/80 text-amber-300 border-amber-700/50"
                        } else {
                            "bg-rose-950/80 text-rose-300 border-rose-700/50"
                        };
                        view! {
                            <div class="flex items-center justify-between text-xs py-1.5 border-b border-slate-800/60 last:border-0">
                                <div>
                                    <span class="font-bold text-white tabular-nums">{log.date}</span>
                                    <span class="text-slate-400 ml-2">{log.trigger}</span>
                                </div>
                                <span class=format!("px-2 py-0.5 rounded-full border font-bold tabular-nums {badge_cls}")>
                                    {format!("{}/10", log.score)}
                                </span>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </Show>
        </div>
    }
}
