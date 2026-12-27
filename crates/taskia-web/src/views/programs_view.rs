use leptos::prelude::*;
use taskia_shared::programs::{PROGRAM_CATEGORY_FILTERS, filter_programs};
use taskia_shared::sla::normalize_search_text;

use crate::state::{ActiveModal, ActiveTab, AppStore};

#[component]
pub fn ProgramsView() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let selected_category = RwSignal::new("all".to_owned());
    let search_query = RwSignal::new(String::new());

    let filtered = Memo::new(move |_| {
        let progs = store.programs.get();
        filter_programs(&progs, &selected_category.get(), &search_query.get())
    });

    let show_anki_banner = Memo::new(move |_| {
        let cat = selected_category.get();
        let q = normalize_search_text(&search_query.get());
        cat == "Idiomas" || q.contains("anki") || q.contains("ingles")
    });

    view! {
        <div class="space-y-5 animate-view-enter pb-28">
            <div class="healthy-card rounded-3xl p-5 space-y-4">
                <div class="flex items-center justify-between gap-3">
                    <div>
                        <h2 class="text-lg font-black text-white">"📚 Catálogo de Programas"</h2>
                        <p class="text-xs text-slate-400">
                            "13+ protocolos de bio-hacking, fuerza TRX, respiración, Anki e Impulse."
                        </p>
                    </div>
                    <button
                        type="button"
                        class="px-3 py-2 rounded-xl bg-slate-800/80 border border-slate-700 text-xs font-bold text-slate-200 hover:bg-slate-700"
                        on:click=move |_| store.active_tab.set(ActiveTab::Inject)
                    >
                        "⚙️ Avanzado (JSON)"
                    </button>
                </div>

                <input
                    type="search"
                    placeholder="Buscar programas o tareas (sin tildes, ej. respiracion, trx, anki)..."
                    class="w-full rounded-xl bg-slate-950 border border-slate-700 px-4 py-2.5 text-sm text-white focus:outline-none focus:border-indigo-500"
                    prop:value=move || search_query.get()
                    on:input=move |ev| search_query.set(event_target_value(&ev))
                />

                <div class="flex gap-1.5 overflow-x-auto pb-1">
                    {PROGRAM_CATEGORY_FILTERS.into_iter().map(|cat| {
                        let label = if cat == "all" { "Todos" } else { cat };
                        view! {
                            <button
                                type="button"
                                class=move || if selected_category.get() == cat {
                                    "shrink-0 px-3 py-1.5 rounded-full text-xs font-bold theme-btn-primary"
                                } else {
                                    "shrink-0 px-3 py-1.5 rounded-full text-xs font-semibold bg-slate-900/70 border border-slate-800 text-slate-300 hover:bg-slate-800"
                                }
                                on:click=move |_| selected_category.set(cat.to_owned())
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            <Show when=move || show_anki_banner.get()>
                <div class="healthy-card rounded-3xl p-5 border border-indigo-500/40 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div>
                        <p class="text-xs font-bold text-indigo-300">"🇬🇧 ENTRENADOR ANKI SRS INTERACTIVO"</p>
                        <p class="text-sm font-bold text-white mt-0.5">
                            "Practica 20 flashcards de Inglés Técnico con voz nativa TTS y Shadowing."
                        </p>
                    </div>
                    <button
                        type="button"
                        class="px-4 py-2.5 rounded-xl theme-btn-primary text-xs font-bold shrink-0"
                        on:click=move |_| store.active_modal.set(ActiveModal::Anki(None))
                    >
                        "Abrir Flashcards Anki"
                    </button>
                </div>
            </Show>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <For
                    each=move || filtered.get()
                    key=|p| (p.id, p.title.clone())
                    children=move |prog| {
                        let prog_preview = prog.clone();
                        let prog_enroll = prog.clone();
                        let item_count = prog.items.len();
                        view! {
                            <div class="healthy-card healthy-card-interactive rounded-3xl p-5 flex flex-col justify-between gap-4">
                                <div class="space-y-2">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="theme-badge px-2.5 py-0.5 rounded-full text-[11px] font-bold">
                                            {prog.category.clone()}
                                        </span>
                                        <span class="text-[11px] text-slate-400 tabular-nums">
                                            {format!("{} días • {item_count} tareas", prog.duration_days)}
                                        </span>
                                    </div>
                                    <h3 class="text-base font-extrabold text-white">{prog.title.clone()}</h3>
                                    <p class="text-xs text-slate-400 leading-relaxed">{prog.description.clone()}</p>
                                </div>
                                <div class="flex gap-2">
                                    <button
                                        type="button"
                                        class="flex-1 py-2.5 rounded-xl bg-slate-800/80 hover:bg-slate-700 text-xs font-bold text-slate-200"
                                        on:click=move |_| store.active_modal.set(ActiveModal::ProgramPreview(prog_preview.clone()))
                                    >
                                        "👁️ Previsualizar"
                                    </button>
                                    <button
                                        type="button"
                                        class="flex-1 py-2.5 rounded-xl theme-btn-primary text-xs font-bold active-bounce"
                                        on:click=move |_| store.enroll_program_action(prog_enroll.clone())
                                    >
                                        "⚡ Cargar Plan"
                                    </button>
                                </div>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}
