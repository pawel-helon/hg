use leptos::prelude::*;
use leptos_router::hooks::use_location;
use strum::Display;

#[derive(Clone, Copy, PartialEq, Eq, Display)]
pub enum Tab {
    Home,
    Community,
    Learn,
    Tournaments,
    Account,
}

impl Tab {
    const ALL: [Self; 5] = [
        Self::Home,
        Self::Community,
        Self::Learn,
        Self::Tournaments,
        Self::Account,
    ];

    fn slug(self) -> String {
        self.to_string().to_ascii_lowercase()
    }

    pub fn current() -> Memo<Self> {
        let query = use_location().query;
        Memo::new(move |_| {
            query.with(|params| {
                let slug = params.get_str("tab").unwrap_or("home");
                Self::ALL
                    .into_iter()
                    .find(|tab| tab.slug() == slug)
                    .unwrap_or(Self::Home)
            })
        })
    }
}

#[component]
pub fn BottomNav(active: Memo<Tab>) -> impl IntoView {
    view! {
        <nav aria-label="Main" class="fixed inset-x-0 bottom-0 z-30 h-[var(--nav-height)] bg-background shadow-[0_-4px_8px_rgb(0_0_0/0.25)]">
            <div class="mx-auto grid h-[63px] max-w-3xl grid-cols-5 px-1 min-[360px]:px-[7px]">
                {Tab::ALL.map(|tab| {
                    let selected = move || active.get() == tab;
                    let slug = tab.slug();
                    let href = if tab == Tab::Home { "?".to_owned() } else { format!("?tab={slug}") };
                    let icon = move || {
                        let style = if selected() { "filled" } else { "outlined" };
                        format!("assets/icons/nav/{slug}-{style}.svg")
                    };
                    view! {
                        <a href=href aria-current=move || selected().then_some("page")
                            class="flex flex-col items-center justify-center rounded-lg text-caption hover:bg-background-hover focus-visible:outline-2 focus-visible:outline-ring">
                            <img class="size-6" src=icon alt=""/>
                            {tab.to_string()}
                        </a>
                    }
                }).collect_view()}
            </div>
        </nav>
    }
}

#[component]
pub fn SectionPage(active: Memo<Tab>) -> impl IntoView {
    view! {
        <main hidden=move || matches!(active.get(), Tab::Home | Tab::Community) class="mx-auto max-w-3xl p-4">
            <h1 class="mb-5 flex items-center gap-2 text-h3">
                <img class="size-6" src="assets/logo.svg" alt="HG"/>
                {move || active.get().to_string()}
            </h1>
            {move || match active.get() {
                Tab::Home | Tab::Community => ().into_any(),
                Tab::Learn => view! {
                    <p>"Choose an open challenge to review the opponent and time control before accepting."</p>
                    <p class="mt-3">"Blitz (5+4) gives each player five minutes plus four seconds per move. Bullet (1+2) gives one minute plus two seconds per move."</p>
                }.into_any(),
                Tab::Tournaments => view! { <p>"No tournaments scheduled."</p> }.into_any(),
                Tab::Account => view! { <p>"Local player · Rating 1500"</p> }.into_any(),
            }}
        </main>
    }
}
