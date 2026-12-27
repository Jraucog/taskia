use leptos::prelude::*;
use taskia_shared::domain::ThemeId;
use taskia_shared::dto::UpdateMeRequestDto;

use crate::state::{ActiveModal, AppStore, today_iso};
use crate::{api, audio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProfileTab {
    Account,
    Themes,
    Coach,
    Badges,
}

#[component]
pub fn UserProfileModal() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let tab = RwSignal::new(ProfileTab::Account);
    let import_text = RwSignal::new(String::new());
    let import_status = RwSignal::new(Option::<String>::None);

    let select_coach = move |coach_id: i64| {
        let Some(token) = store.auth_token.get_untracked() else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let req = UpdateMeRequestDto {
                coach_id: Some(coach_id),
                notifications_enabled: None,
                intensity_level: None,
            };
            match api::update_me(&token, &req).await {
                Ok(updated_user) => {
                    store.current_user.set(Some(updated_user));
                    audio::play_celebration_chime();
                    store.notify("Coach actualizado.");
                }
                Err(e) => store.notify(format!("Error actualizando coach: {e}")),
            }
        });
    };

    view! {
        <div class="fixed inset-0 z-50 bg-slate-950/80 backdrop-blur-sm flex items-center justify-center p-3 overflow-y-auto">
            <div class="w-full max-w-lg healthy-card rounded-3xl overflow-hidden max-h-[90vh] flex flex-col animate-fade-in">
                <div class="p-4 border-b border-slate-800 flex items-center justify-between">
                    <div>
                        <h3 class="font-black text-base text-white">"👤 Perfil & Sistema"</h3>
                        <p class="text-[11px] text-slate-400">
                            {move || store.current_user.get().map_or_else(|| "Cuenta local".to_owned(), |u| format!("@{} • {}", u.username, u.email))}
                        </p>
                    </div>
                    <button
                        type="button"
                        class="w-9 h-9 rounded-xl bg-slate-800 text-slate-300 font-bold"
                        on:click=move |_| store.active_modal.set(ActiveModal::None)
                    >
                        "✕"
                    </button>
                </div>

                <div class="grid grid-cols-4 gap-1 p-2 bg-slate-950/60 border-b border-slate-800">
                    {[(ProfileTab::Account, "Cuenta"), (ProfileTab::Themes, "7 Temas"), (ProfileTab::Coach, "Coach"), (ProfileTab::Badges, "16 Logros")]
                        .into_iter()
                        .map(|(t, lbl)| view! {
                            <button
                                type="button"
                                class=move || if tab.get() == t {
                                    "py-2 rounded-xl theme-btn-primary text-xs font-bold"
                                } else {
                                    "py-2 rounded-xl text-xs font-semibold text-slate-400 hover:text-white"
                                }
                                on:click=move |_| tab.set(t)
                            >
                                {lbl}
                            </button>
                        })
                        .collect_view()}
                </div>

                <div class="p-4 overflow-y-auto space-y-4">
                    <Show when=move || tab.get() == ProfileTab::Account>
                        <div class="grid grid-cols-3 gap-2 text-center">
                            <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3">
                                <p class="text-lg font-black text-emerald-400 tabular-nums">
                                    {move || store.metrics.get().map_or(0, |m| m.healthy_habits)}
                                </p>
                                <p class="text-[10px] text-slate-400">"Hábitos Sanos"</p>
                            </div>
                            <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3">
                                <p class="text-lg font-black text-indigo-400 tabular-nums">
                                    {move || format!("{:.0}%", store.metrics.get().map_or(100.0, |m| m.today_compliance_percent))}
                                </p>
                                <p class="text-[10px] text-slate-400">"Hoy"</p>
                            </div>
                            <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3">
                                <p class="text-lg font-black text-amber-400 tabular-nums">
                                    {move || format!("{}/16", store.badges.get().iter().filter(|b| b.unlocked).count())}
                                </p>
                                <p class="text-[10px] text-slate-400">"Logros"</p>
                            </div>
                        </div>

                        <div class="flex gap-2">
                            <button
                                type="button"
                                class="flex-1 py-2.5 rounded-xl bg-indigo-950/60 border border-indigo-700/50 text-indigo-300 text-xs font-bold"
                                on:click=move |_| store.active_modal.set(ActiveModal::SkillTree)
                            >
                                "🌳 Árbol RPG"
                            </button>
                            <button
                                type="button"
                                class="flex-1 py-2.5 rounded-xl bg-emerald-950/60 border border-emerald-700/50 text-emerald-300 text-xs font-bold"
                                on:click=move |_| store.active_modal.set(ActiveModal::ShareSnapshot)
                            >
                                "📸 Tarjeta Mastery"
                            </button>
                        </div>

                        // Offline Portability JSON Backup Export/Import
                        <div class="rounded-2xl bg-slate-950/70 border border-slate-800 p-3.5 space-y-2.5">
                            <p class="text-xs font-bold text-white">"💾 Portabilidad Offline (Respaldo JSON)"</p>
                            <button
                                type="button"
                                class="w-full py-2 rounded-xl bg-slate-800 hover:bg-slate-700 text-xs font-bold text-slate-200"
                                on:click=move |_| {
                                    let json = AppStore::export_backup_json();
                                    audio::download_json_file(&format!("taskia-backup-{}.json", today_iso()), &json);
                                    store.notify("Respaldo JSON descargado.");
                                }
                            >
                                "⬇️ Exportar Respaldo JSON"
                            </button>
                            <textarea
                                rows="3"
                                placeholder="Pega aquí un respaldo JSON para restaurar..."
                                class="w-full rounded-xl bg-slate-900 border border-slate-700 p-2 text-[11px] font-mono text-slate-200"
                                prop:value=move || import_text.get()
                                on:input=move |ev| import_text.set(event_target_value(&ev))
                            />
                            <button
                                type="button"
                                class="w-full py-2 rounded-xl bg-indigo-600/80 hover:bg-indigo-500 text-xs font-bold text-white"
                                on:click=move |_| {
                                    match AppStore::import_backup_json(&import_text.get_untracked()) {
                                        Ok(n) => {
                                            import_status.set(Some(format!("Restauradas {n} claves. Recarga para aplicar.")));
                                            store.refresh_all();
                                        }
                                        Err(e) => import_status.set(Some(e)),
                                    }
                                }
                            >
                                "⬆️ Importar Respaldo JSON"
                            </button>
                            <Show when=move || import_status.get().is_some()>
                                <p class="text-[11px] text-emerald-300">{move || import_status.get().unwrap_or_default()}</p>
                            </Show>
                        </div>

                        <button
                            type="button"
                            class="w-full py-2.5 rounded-xl bg-red-950/70 border border-red-700/60 text-red-300 text-xs font-bold"
                            on:click=move |_| store.logout()
                        >
                            "🚪 Cerrar Sesión"
                        </button>
                    </Show>

                    <Show when=move || tab.get() == ProfileTab::Themes>
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                            {ThemeId::ALL.into_iter().map(|t| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || if store.theme.get() == t {
                                            "p-3.5 rounded-2xl border-2 border-emerald-400 bg-slate-900/80 text-left space-y-1"
                                        } else {
                                            "p-3.5 rounded-2xl border border-slate-800 bg-slate-950/60 text-left space-y-1 hover:border-slate-600"
                                        }
                                        on:click=move |_| store.set_theme(t)
                                    >
                                        <div class="flex items-center justify-between">
                                            <span class="font-bold text-xs text-white">
                                                {format!("{} {}", t.icon(), t.label())}
                                            </span>
                                            {move || (store.theme.get() == t).then(|| view! { <span class="text-emerald-400">"✓"</span> })}
                                        </div>
                                        <p class="text-[11px] text-slate-400">{t.description()}</p>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </Show>

                    <Show when=move || tab.get() == ProfileTab::Coach>
                        <div class="space-y-3">
                            {move || store.coaches.get().into_iter().map(|c| {
                                let cid = c.id;
                                let selected = store
                                    .current_user
                                    .get()
                                    .and_then(|u| u.coach_preference)
                                    .and_then(|p| p.coach)
                                    == Some(cid);
                                view! {
                                    <button
                                        type="button"
                                        class=if selected {
                                            "w-full p-4 rounded-2xl border-2 border-indigo-400 bg-indigo-950/40 text-left space-y-1.5"
                                        } else {
                                            "w-full p-4 rounded-2xl border border-slate-800 bg-slate-950/60 text-left space-y-1.5 hover:border-slate-600"
                                        }
                                        on:click=move |_| select_coach(cid)
                                    >
                                        <div class="flex items-center justify-between">
                                            <span class="font-extrabold text-sm text-white">
                                                {format!("{} {}", c.avatar_emoji, c.name)}
                                            </span>
                                            {selected.then(|| view! { <span class="text-xs text-indigo-300 font-bold">"Activo ✓"</span> })}
                                        </div>
                                        <p class="text-[11px] text-indigo-300">{c.tone_display}</p>
                                        <p class="text-xs text-slate-400">{c.bio}</p>
                                        <p class="text-[11px] italic text-slate-300">{format!("“{}”", c.morning_quote)}</p>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </Show>

                    <Show when=move || tab.get() == ProfileTab::Badges>
                        <div class="grid grid-cols-2 sm:grid-cols-3 gap-2.5">
                            {move || store.badges.get().into_iter().map(|b| {
                                let cls = if b.unlocked {
                                    "p-3 rounded-2xl bg-emerald-950/40 border border-emerald-500/40 text-center space-y-1"
                                } else {
                                    "p-3 rounded-2xl bg-slate-950/60 border border-slate-800 opacity-50 text-center space-y-1"
                                };
                                view! {
                                    <div class=cls>
                                        <div class="text-2xl">{b.icon}</div>
                                        <p class="text-xs font-bold text-white">{b.name}</p>
                                        <p class="text-[10px] text-slate-400 leading-tight">{b.description}</p>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}
