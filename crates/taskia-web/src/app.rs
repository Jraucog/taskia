use leptos::prelude::*;

use crate::audio;
use crate::components::anxiety_modals::{
    AnxietyAssessmentModal, ColorHarmonyGame, DailyAnxietyCheckInModal, GroundingSOSModal,
    ZenBubblePopGame, ZenPathTracingGame,
};
use crate::components::dock::FloatingDock;
use crate::components::habit_modals::{
    BrianTracyConfirmModal, HabitDetailModal, HabitFormModal, ProgramPreviewModal, ShareModal,
    ShareSnapshotModal,
};
use crate::components::header::Header;
use crate::components::profile_modal::UserProfileModal;
use crate::components::vision_modals::{GoalsReferenceModal, GrillMeModal, VisionCardEditModal};
use crate::components::wellness_modals::{
    AnkiInteractiveModal, BreathingModal, SkillTreeModal, TacticalFocusSessionModal,
};
use crate::state::{ActiveModal, ActiveTab, AppStore};
use crate::views::anxiety_view::AnxietyView;
use crate::views::auth_view::AuthView;
use crate::views::calendar_view::CalendarView;
use crate::views::inject_view::InjectView;
use crate::views::programs_view::ProgramsView;
use crate::views::today_view::TodayView;
use crate::views::vision_view::VisionView;

fn apply_hash_route(store: &AppStore) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Ok(hash) = win.location().hash() else {
        return;
    };
    match hash.to_ascii_lowercase().as_str() {
        "#sos" => store.active_modal.set(ActiveModal::GroundingSos),
        "#ansiedad" => store.active_tab.set(ActiveTab::Anxiety),
        "#breathe" => store.active_modal.set(ActiveModal::Breathing(None)),
        "#skills" => store.active_modal.set(ActiveModal::SkillTree),
        "#anki" | "#ingles" | "#flashcards" => store.active_modal.set(ActiveModal::Anki(None)),
        _ => {}
    }
}

#[component]
pub fn App() -> impl IntoView {
    let store = AppStore::hydrate();
    provide_context(store);

    // Initial hydration sync + hash deep-link routing
    Effect::new(move |_| {
        if store.auth_token.get().is_some() {
            store.refresh_all();
            apply_hash_route(&store);
        }
    });

    // Global 1-second inter-set rest timer countdown
    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));

    wasm_bindgen_futures::spawn_local(async move {
        let mut poll_ticks = 0u32;
        while alive.get_untracked() {
            gloo_timers::future::TimeoutFuture::new(1000).await;
            if !alive.get_untracked() {
                break;
            }
            if let Some(secs) = store.rest_timer_secs.get_untracked() {
                if secs <= 1 {
                    store.rest_timer_secs.set(None);
                    audio::play_rest_bell();
                    audio::vibrate_celebrate();
                    store.notify("⏱️ ¡Descanso terminado! Siguiente serie.");
                } else {
                    store.rest_timer_secs.set(Some(secs - 1));
                }
            }
            poll_ticks += 1;
            if poll_ticks >= 20 {
                poll_ticks = 0;
                if store.auth_token.get_untracked().is_some() && store.is_online.get_untracked() {
                    store.refresh_all();
                }
            }
        }
    });

    view! {
        <Show
            when=move || store.auth_token.get().is_some()
            fallback=|| view! { <AuthView /> }
        >
            <div class="min-h-screen flex flex-col">
                <Header />

                <Show when=move || store.toast_message.get().is_some()>
                    <div class="fixed top-16 left-1/2 -translate-x-1/2 z-50 px-4 py-2 rounded-full bg-emerald-600 text-white text-xs font-bold shadow-2xl animate-island-enter">
                        {move || store.toast_message.get().unwrap_or_default()}
                    </div>
                </Show>

                <main class="flex-1 max-w-3xl w-full mx-auto px-3 pt-4">
                    {move || match store.active_tab.get() {
                        ActiveTab::Today => view! { <TodayView /> }.into_any(),
                        ActiveTab::Anxiety => view! { <AnxietyView /> }.into_any(),
                        ActiveTab::Calendar => view! { <CalendarView /> }.into_any(),
                        ActiveTab::Vision => view! { <VisionView /> }.into_any(),
                        ActiveTab::Programs => view! { <ProgramsView /> }.into_any(),
                        ActiveTab::Inject => view! { <InjectView /> }.into_any(),
                    }}
                </main>

                <FloatingDock />

                // Global Modal Portal
                {move || match store.active_modal.get() {
                    ActiveModal::None => view! { <div /> }.into_any(),
                    ActiveModal::HabitForm(editing, plan) => view! { <HabitFormModal editing=editing default_plan=plan /> }.into_any(),
                    ActiveModal::HabitDetail(h) => view! { <HabitDetailModal habit=h /> }.into_any(),
                    ActiveModal::BrianTracyConfirm(h) => view! { <BrianTracyConfirmModal habit=h /> }.into_any(),
                    ActiveModal::Breathing(h) => view! { <BreathingModal habit=h /> }.into_any(),
                    ActiveModal::Anki(h) => view! { <AnkiInteractiveModal habit=h /> }.into_any(),
                    ActiveModal::SkillTree => view! { <SkillTreeModal /> }.into_any(),
                    ActiveModal::FocusSession => view! { <TacticalFocusSessionModal /> }.into_any(),
                    ActiveModal::UserProfile => view! { <UserProfileModal /> }.into_any(),
                    ActiveModal::GrillMe => view! { <GrillMeModal /> }.into_any(),
                    ActiveModal::VisionEdit(card) => view! { <VisionCardEditModal card=card /> }.into_any(),
                    ActiveModal::GoalsReference => view! { <GoalsReferenceModal /> }.into_any(),
                    ActiveModal::ShareHabit(h) => {
                        let shared = h.shared_with_usernames.clone();
                        view! { <ShareModal habit=Some(h) plan_name=None initial_shared=shared /> }.into_any()
                    }
                    ActiveModal::SharePlan(pn, shared) => {
                        view! { <ShareModal habit=None plan_name=Some(pn) initial_shared=shared /> }.into_any()
                    }
                    ActiveModal::ShareSnapshot => view! { <ShareSnapshotModal /> }.into_any(),
                    ActiveModal::ProgramPreview(p) => view! { <ProgramPreviewModal program=p /> }.into_any(),
                    ActiveModal::AnxietyAssessment => view! { <AnxietyAssessmentModal /> }.into_any(),
                    ActiveModal::AnxietyCheckIn => view! { <DailyAnxietyCheckInModal /> }.into_any(),
                    ActiveModal::GroundingSos => view! { <GroundingSOSModal /> }.into_any(),
                    ActiveModal::ZenBubblePop => view! { <ZenBubblePopGame /> }.into_any(),
                    ActiveModal::ColorHarmony => view! { <ColorHarmonyGame /> }.into_any(),
                    ActiveModal::ZenPathTracing => view! { <ZenPathTracingGame /> }.into_any(),
                }}
            </div>
        </Show>
    }
}
