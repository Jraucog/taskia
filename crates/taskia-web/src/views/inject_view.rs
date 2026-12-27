use leptos::prelude::*;
use taskia_shared::dto::ProgramInjectRequestDto;

use crate::api;
use crate::state::{ActiveTab, AppStore};

const SAMPLE_PROGRAM_JSON: &str = r#"{
  "title": "Movilidad & Tendones 14 Días",
  "description": "Protocolo diario de dorsiflexión, caderas y columna torácica.",
  "category": "Fuerza & Condición Física",
  "duration_days": 14,
  "items": [
    {
      "title": "Dorsiflexión de tobillo en pared",
      "habit_type": "numeric",
      "target_value": 3,
      "unit": "series",
      "estimated_minutes": 8,
      "description": "3 series x 10 repeticiones controladas por pierna"
    },
    {
      "title": "Apertura torácica + respiración nasal",
      "habit_type": "boolean",
      "target_value": 1,
      "unit": "",
      "estimated_minutes": 5,
      "description": "5 minutos de movilidad fluida"
    }
  ]
}"#;

#[component]
pub fn InjectView() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let json_text = RwSignal::new(SAMPLE_PROGRAM_JSON.to_owned());
    let status_msg = RwSignal::new(Option::<(bool, String)>::None);
    let busy = RwSignal::new(false);

    let on_inject = move |_| {
        let raw = json_text.get_untracked();
        let parsed: Result<ProgramInjectRequestDto, _> = serde_json::from_str(&raw);
        match parsed {
            Err(err) => {
                status_msg.set(Some((false, format!("JSON inválido: {err}"))));
            }
            Ok(req) => {
                let Some(token) = store.auth_token.get_untracked() else {
                    status_msg.set(Some((false, "Inicia sesión primero.".to_owned())));
                    return;
                };
                busy.set(true);
                wasm_bindgen_futures::spawn_local(async move {
                    match api::inject_program(&token, &req).await {
                        Ok(created) => {
                            status_msg.set(Some((
                                true,
                                format!(
                                    "Programa '{}' inyectado con éxito (ID {}).",
                                    created.title, created.id
                                ),
                            )));
                            store.refresh_all();
                        }
                        Err(e) => {
                            status_msg.set(Some((false, e.to_string())));
                        }
                    }
                    busy.set(false);
                });
            }
        }
    };

    view! {
        <div class="space-y-4 animate-view-enter pb-28">
            <div class="healthy-card rounded-3xl p-5 space-y-4">
                <div class="flex items-center justify-between">
                    <div>
                        <h2 class="text-lg font-black text-white">"⚙️ Inyector de Programas (API)"</h2>
                        <p class="text-xs text-slate-400">
                            "Crea plantillas completas vía JSON directo hacia `POST /api/programs/inject/`."
                        </p>
                    </div>
                    <button
                        type="button"
                        class="px-3 py-1.5 rounded-xl bg-slate-800 text-xs font-bold text-slate-200"
                        on:click=move |_| store.active_tab.set(ActiveTab::Programs)
                    >
                        "← Volver"
                    </button>
                </div>

                <textarea
                    rows="14"
                    class="w-full rounded-2xl bg-slate-950 border border-slate-700 p-4 font-mono text-xs text-emerald-300 focus:outline-none focus:border-indigo-500"
                    prop:value=move || json_text.get()
                    on:input=move |ev| json_text.set(event_target_value(&ev))
                />

                <Show when=move || status_msg.get().is_some()>
                    {move || {
                        let (ok, msg) = status_msg.get().unwrap_or((false, String::new()));
                        let cls = if ok {
                            "rounded-xl bg-emerald-950/70 border border-emerald-700/50 p-3 text-xs text-emerald-300"
                        } else {
                            "rounded-xl bg-red-950/70 border border-red-700/50 p-3 text-xs text-red-300"
                        };
                        view! { <div class=cls>{msg}</div> }
                    }}
                </Show>

                <button
                    type="button"
                    disabled=move || busy.get()
                    class="w-full py-3 rounded-xl theme-btn-primary text-sm font-bold active-bounce disabled:opacity-50"
                    on:click=on_inject
                >
                    {move || if busy.get() { "Inyectando..." } else { "🚀 Inyectar Programa en Catálogo" }}
                </button>
            </div>
        </div>
    }
}
