use leptos::prelude::*;
use leptos_router::hooks::use_location;
use strum::Display;
use hg::ui::dropdown_menu::{DropdownMenu, DropdownMenuAction, DropdownMenuAlign, DropdownMenuContent, DropdownMenuTrigger};

#[derive(Clone, Copy, PartialEq, Eq, Display)]
pub enum Tab {
    Home,
    Community,
    Learn,
    Tournaments,
    MyGames,
}

impl Tab {
    const ALL: [Self; 5] = [
        Self::Home,
        Self::Community,
        Self::Learn,
        Self::Tournaments,
        Self::MyGames,
    ];

    fn slug(self) -> String {
        match self {
            Self::MyGames => "my-games".to_owned(),
            _ => self.to_string().to_ascii_lowercase(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::MyGames => "My Games",
            _ => match self {
                Self::Home => "Home",
                Self::Community => "Community",
                Self::Learn => "Learn",
                Self::Tournaments => "Tournaments",
                Self::MyGames => unreachable!(),
            },
        }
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
pub fn SiteHeader() -> impl IntoView {
    view! {
        <header class="flex h-[60px] items-center justify-between p-0">
            <a href="?" aria-label="HiveGame home" class="inline-flex items-center rounded focus-visible:outline-2 focus-visible:outline-ring">
                <img class="h-9 w-[66px]" src="assets/hive_logo.svg" alt="HiveGame"/>
            </a>
            <DropdownMenu align=DropdownMenuAlign::End>
                <DropdownMenuTrigger class="size-9 cursor-pointer rounded-full border-0 bg-transparent p-0 hover:opacity-80" attr:aria-label="Open account menu">
                    <img class="size-9 rounded-full object-cover" src="assets/avatar.png" alt=""/>
                </DropdownMenuTrigger>
                <DropdownMenuContent class="border-border bg-background text-foreground">
                    <DropdownMenuAction href="?tab=my-games" class="rounded px-3 py-2">"My Games"</DropdownMenuAction>
                </DropdownMenuContent>
            </DropdownMenu>
        </header>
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
                        let icon_name = if tab == Tab::MyGames { "swords" } else { &slug };
                        format!("assets/icons/nav/{icon_name}-{style}.svg")
                    };
                    view! {
                        <a href=href aria-current=move || selected().then_some("page")
                            class="flex flex-col items-center justify-center rounded-lg text-caption hover:bg-background-hover focus-visible:outline-2 focus-visible:outline-ring">
                            <img class="size-6" src=icon alt=""/>
                            {tab.label()}
                        </a>
                    }
                }).collect_view()}
            </div>
        </nav>
    }
}

#[component]
pub fn SiteFooter() -> impl IntoView {
    let link_class = "text-sm text-muted-foreground transition-colors hover:text-foreground";
    view! {
        <footer class="bg-background px-4 pb-6 text-foreground">
            <div class="mx-auto max-w-3xl border-t border-border pt-8">
                <div class="max-w-xl">
                    <h2 class="text-h3">"Free Hive for everyone, forever"</h2>
                    <p class="mt-2 text-sm leading-6 text-muted-foreground">
                        "No ads, no subscriptions. HiveGame is an open source community project, built by volunteers and supported by players."
                    </p>
                    <a class="mt-3 inline-flex h-9 items-center rounded-lg bg-muted px-3 text-sm font-semibold text-foreground transition-colors hover:bg-background-hover"
                        href="https://hivegame.com/donate" target="_blank" rel="noopener noreferrer">
                        "Support HiveGame"
                    </a>
                </div>
                <div class="mt-8 grid grid-cols-1 gap-x-6 gap-y-7 sm:grid-cols-4">
                    <div class="grid content-start gap-2">
                        <h3 class="text-sm font-semibold">"Community"</h3>
                        <a class=link_class href="https://discord.gg/jNTjr5vj9Z" target="_blank" rel="noopener noreferrer">"HiveGame Discord"</a>
                        <a class=link_class href="https://discord.com/invite/djdQZPFa7E" target="_blank" rel="noopener noreferrer">"World Hive Community"</a>
                        <a class=link_class href="https://hivegame.com/resources">"Resources"</a>
                        <a class=link_class href="https://hivegame.com/faq">"FAQ"</a>
                    </div>
                    <div class="grid content-start gap-2">
                        <h3 class="text-sm font-semibold">"Open source"</h3>
                        <a class=link_class href="https://github.com/hiveboardgame/hive" target="_blank" rel="noopener noreferrer">"Source code"</a>
                        <a class=link_class href="https://github.com/hiveboardgame/hive/blob/main/CONTRIBUTING.md" target="_blank" rel="noopener noreferrer">"Contribute"</a>
                        <a class=link_class href="https://github.com/hiveboardgame/hive/issues" target="_blank" rel="noopener noreferrer">"Report a bug"</a>
                        <a class=link_class href="https://github.com/hiveboardgame/hive/blob/main/LICENSE.md" target="_blank" rel="noopener noreferrer">"AGPL-3.0 license"</a>
                    </div>
                    <div class="grid content-start gap-2">
                        <h3 class="text-sm font-semibold">"Support"</h3>
                        <a class=link_class href="https://hivegame.com/donate" target="_blank" rel="noopener noreferrer">"Donate"</a>
                        <a class=link_class href="https://www.gen42.com/" target="_blank" rel="noopener noreferrer">"Buy the game"</a>
                    </div>
                    <div class="grid content-start gap-2">
                        <h3 class="text-sm font-semibold">"Legal"</h3>
                        <a class=link_class href="https://hivegame.com/privacy" target="_blank" rel="noopener noreferrer">"Privacy"</a>
                        <a class=link_class href="https://hivegame.com/terms" target="_blank" rel="noopener noreferrer">"Terms"</a>
                    </div>
                </div>
                <p class="mt-8 border-t border-border pt-4 text-xs leading-5 text-muted-foreground">
                    "Hive® is a registered trademark of Gen42 Games. Official Hive artwork belongs to Gen42 Games and is not covered by the open source license."
                </p>
            </div>
        </footer>
    }
}

#[component]
pub fn SectionPage(active: Memo<Tab>) -> impl IntoView {
    view! {
        <main hidden=move || matches!(active.get(), Tab::Home | Tab::Community) class="mx-auto max-w-3xl px-3 pb-16">
            <SiteHeader/>
            <h1 class="mb-5 flex items-center gap-2 text-h3">
                {move || active.get().to_string()}
            </h1>
            {move || match active.get() {
                Tab::Home | Tab::Community => ().into_any(),
                Tab::Learn => view! {
                    <p>"Choose an open challenge to review the opponent and time control before accepting."</p>
                    <p class="mt-3">"Blitz (5+4) gives each player five minutes plus four seconds per move. Bullet (1+2) gives one minute plus two seconds per move."</p>
                }.into_any(),
                Tab::Tournaments => view! { <p>"No tournaments scheduled."</p> }.into_any(),
                Tab::MyGames => view! { <p>"Your games will appear here."</p> }.into_any(),
            }}
        </main>
    }
}
