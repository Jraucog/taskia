use leptos::prelude::*;

use crate::audio;
use crate::state::{ActiveTab, AppStore};

#[component]
pub fn FloatingDock() -> impl IntoView {
    let store = expect_context::<AppStore>();

    let tabs = [
        (ActiveTab::Today, "💪", "Hoy"),
        (ActiveTab::Anxiety, "🧠", "Ansiedad"),
        (ActiveTab::Calendar, "📊", "Progreso"),
        (ActiveTab::Vision, "🧭", "Visión"),
        (ActiveTab::Programs, "📚", "Catálogo"),
    ];

    view! {
        <nav class="fixed bottom-3 left-0 right-0 z-40 px-3 safe-bottom pwa-standalone-nav pointer-events-none">
            <div class="max-w-md mx-auto pwa-dock-container pointer-events-auto rounded-full bg-slate-900/90 backdrop-blur-xl border border-slate-700/70 shadow-2xl p-1.5 grid grid-cols-5 gap-1">
                {tabs.into_iter().map(|(tab, icon, label)| {
                    let is_active = move || {
                        let cur = store.active_tab.get();
                        cur == tab || (tab == ActiveTab::Programs && cur == ActiveTab::Inject)
                    };
                    view! {
                        <button
                            type="button"
                            class=move || if is_active() {
                                "min-h-12 rounded-full theme-btn-primary flex flex-col items-center justify-center gap-0.5 text-[10px] font-black active-bounce"
                            } else {
                                "min-h-12 rounded-full text-slate-400 hover:text-white flex flex-col items-center justify-center gap-0.5 text-[10px] font-semibold active-bounce"
                            }
                            on:click=move |_| {
                                audio::vibrate_ms(12);
                                if tab == ActiveTab::Today {
                                    store.selected_plan.set(None);
                                }
                                store.active_tab.set(tab);
                            }
                        >
                            <span class="text-base leading-none">{icon}</span>
                            <span>{label}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
        </nav>
    }
}
