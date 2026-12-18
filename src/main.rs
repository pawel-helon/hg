mod community;
mod home;
mod my_games;
mod navigation;
mod sample;

use hg::ui::sonner::{SonnerPosition, SonnerToaster};
use home::Home;
use leptos::prelude::*;
use leptos_router::components::Router;
use navigation::{BottomNav, SectionPage, SiteFooter, Tab};

fn main() {
    leptos::mount::mount_to_body(|| view! { <Router><App /></Router> });
}

#[component]
fn App() -> impl IntoView {
    let active = Tab::current();
    view! {
        <div class="[--nav-height:calc(63px+env(safe-area-inset-bottom))] pb-[var(--nav-height)]">
            // Keep Home mounted so switching tabs preserves local challenges and games.
            <div hidden=move || active.get() != Tab::Home><Home /></div>
            <div hidden=move || active.get() != Tab::Community><community::Community /></div>
            <div hidden=move || active.get() != Tab::MyGames><my_games::MyGames /></div>
            <SectionPage active />
            <div hidden=move || active.get() == Tab::MyGames><SiteFooter /></div>
            <BottomNav active />
            <SonnerToaster position=SonnerPosition::TopCenter />
        </div>
    }
}
