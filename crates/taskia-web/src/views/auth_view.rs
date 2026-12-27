use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;

use crate::api;
use crate::state::AppStore;

#[component]
pub fn AuthView() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let is_register = RwSignal::new(false);
    let username = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error_msg = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(false);

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let u = username.get_untracked().trim().to_owned();
        let e = email.get_untracked().trim().to_owned();
        let p = password.get_untracked();
        if u.is_empty() || p.is_empty() {
            error_msg.set(Some("Completa usuario y contraseña.".to_owned()));
            return;
        }
        loading.set(true);
        error_msg.set(None);
        let reg = is_register.get_untracked();
        wasm_bindgen_futures::spawn_local(async move {
            let res = if reg {
                api::register(&u, &e, &p).await
            } else {
                api::login(&u, &p).await
            };
            match res {
                Ok(auth) => {
                    let _ = LocalStorage::set("taskia_token", &auth.tokens.access);
                    let _ = LocalStorage::set("taskia_user", &auth.user);
                    store.auth_token.set(Some(auth.tokens.access));
                    store.current_user.set(Some(auth.user));
                    store.refresh_all();
                }
                Err(err) => {
                    error_msg.set(Some(err.to_string()));
                }
            }
            loading.set(false);
        });
    };

    view! {
        <div class="min-h-screen flex items-center justify-center p-4">
            <div class="w-full max-w-md healthy-card rounded-3xl p-8 space-y-6 animate-fade-in">
                <div class="text-center space-y-2">
                    <div class="inline-flex items-center justify-center w-14 h-14 rounded-2xl bg-indigo-600/20 border border-indigo-500/30 text-3xl">
                        "⚡"
                    </div>
                    <h1 class="text-2xl font-black tracking-tight text-white">"TASKIA"</h1>
                    <p class="text-xs text-slate-400">
                        "Sistema Operativo de Rendimiento & Bio-Hacking — 100% Rust"
                    </p>
                </div>

                <form on:submit=on_submit class="space-y-4">
                    <div>
                        <label class="block text-xs font-semibold text-slate-300 mb-1">"Usuario"</label>
                        <input
                            type="text"
                            required
                            placeholder="Tu nombre de usuario"
                            class="w-full rounded-xl bg-slate-950 border border-slate-700 px-4 py-3 text-sm text-white focus:outline-none focus:border-indigo-500"
                            prop:value=move || username.get()
                            on:input=move |ev| username.set(event_target_value(&ev))
                        />
                    </div>

                    <Show when=move || is_register.get()>
                        <div>
                            <label class="block text-xs font-semibold text-slate-300 mb-1">"Email (opcional)"</label>
                            <input
                                type="email"
                                placeholder="tu@email.com"
                                class="w-full rounded-xl bg-slate-950 border border-slate-700 px-4 py-3 text-sm text-white focus:outline-none focus:border-indigo-500"
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                        </div>
                    </Show>

                    <div>
                        <label class="block text-xs font-semibold text-slate-300 mb-1">"Contraseña"</label>
                        <input
                            type="password"
                            required
                            placeholder="Mínimo 6 caracteres"
                            class="w-full rounded-xl bg-slate-950 border border-slate-700 px-4 py-3 text-sm text-white focus:outline-none focus:border-indigo-500"
                            prop:value=move || password.get()
                            on:input=move |ev| password.set(event_target_value(&ev))
                        />
                    </div>

                    <Show when=move || error_msg.get().is_some()>
                        <div class="rounded-xl bg-red-950/70 border border-red-700/60 px-4 py-2.5 text-xs text-red-300">
                            {move || error_msg.get().unwrap_or_default()}
                        </div>
                    </Show>

                    <button
                        type="submit"
                        disabled=move || loading.get()
                        class="w-full theme-btn-primary rounded-xl py-3 font-bold text-sm active-bounce disabled:opacity-50"
                    >
                        {move || {
                            if loading.get() {
                                "Procesando..."
                            } else if is_register.get() {
                                "Crear Cuenta Élite"
                            } else {
                                "Iniciar Sesión"
                            }
                        }}
                    </button>
                </form>

                <div class="text-center pt-2 border-t border-slate-800">
                    <button
                        type="button"
                        class="text-xs text-indigo-400 hover:underline"
                        on:click=move |_| {
                            is_register.update(|v| *v = !*v);
                            error_msg.set(None);
                        }
                    >
                        {move || if is_register.get() {
                            "¿Ya tienes cuenta? Inicia sesión"
                        } else {
                            "¿Nuevo en Taskia? Crea tu cuenta"
                        }}
                    </button>
                </div>
            </div>
        </div>
    }
}
