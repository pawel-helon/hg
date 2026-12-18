use crate::navigation::SiteHeader;
use crate::sample::{COMMUNITY, Player, TIME_CONTROLS};
use hg::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use hg::ui::input::{Input, InputType};
use leptos::prelude::*;

const DISCORD_INVITE: &str = "https://discord.com/invite/6xSHDuxv3";

#[component]
fn TeamCupCard() -> impl IntoView {
    view! {
        <article class="relative h-[188px] w-[300px] shrink-0 overflow-hidden rounded-[6px] border border-border bg-[#0d0b0a] p-3">
            <img class="pointer-events-none absolute -right-30 -top-[92px] size-[280px] opacity-40" src="assets/home/board0.png" alt=""/>
            <div class="relative z-10">
                <h3 class="text-h5">"Team Cup 2027"</h3>
                <p class="mt-5 max-w-[272px] text-p-small-thin">
                    "The competition kicks off in January! 🏆 Ready to put your teamwork, strategy, and skills to the test? Gather your friends, build your dream team, and get ready for the challenge!"
                </p>
            </div>
            <div class="absolute inset-x-3 bottom-3 flex items-center justify-end gap-2">
                <a class="inline-flex h-8 items-center rounded-[10px] border border-border px-2.5 text-p-small-thick hover:bg-muted" href="#players">"Find team"</a>
                <a class="inline-flex h-8 items-center rounded-[10px] bg-[#7129df] px-2.5 text-p-small-thick hover:bg-[#8039ef]" href=DISCORD_INVITE target="_blank" rel="noopener noreferrer">"Sign up"</a>
            </div>
        </article>
    }
}

#[component]
fn DiscordCard() -> impl IntoView {
    view! {
        <a href=DISCORD_INVITE target="_blank" rel="noopener noreferrer"
            aria-label="Join Discord Community (opens in a new tab)"
            class="group relative block h-[188px] w-[300px] shrink-0 overflow-hidden rounded-[6px] bg-[#5321ed] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring">
            <img class="absolute inset-0 size-full object-cover object-right" src="assets/community/discord-scene.svg" alt=""/>
            <img class="absolute top-3 left-3 w-[124px]" src="assets/community/discord.svg" alt="Discord"/>
            <h3 class="absolute top-[62px] left-3 text-h3">"Meet us on Discord"</h3>
            <div class="absolute top-[96px] left-3 flex gap-1 text-[9px] font-semibold text-background">
                <span class="flex h-6 items-center gap-1.5 rounded-full bg-white pr-2.5 pl-[7px]">
                    <span class="size-2 rounded-full bg-[#23a559]"></span>"45 online"
                </span>
                <span class="flex h-6 items-center rounded-full bg-white px-2.5">"366 members"</span>
            </div>
            <span class="absolute right-3 bottom-3 grid h-8 w-[138px] place-items-center rounded-[10px] bg-black text-p-base-thick text-white shadow-md group-hover:bg-zinc-900">
                "Join Community"
            </span>
        </a>
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Sort {
    #[default]
    Original,
    Highest,
    Lowest,
}

fn directory(top: bool, control: usize, query: &str, sort: Sort) -> Vec<Player> {
    let search = query.trim().to_lowercase();
    let mut players: Vec<_> = COMMUNITY
        .iter()
        .copied()
        .filter(|(p, _)| top || p.name.to_lowercase().contains(&search))
        .map(|(mut p, ratings)| {
            if top {
                p.rating = ratings[control];
            }
            p
        })
        .collect();
    if top || sort == Sort::Highest {
        players.sort_by_key(|p| std::cmp::Reverse(p.rating));
    } else if sort == Sort::Lowest {
        players.sort_by_key(|p| p.rating);
    }
    players
}

#[component]
pub fn Community() -> impl IntoView {
    let top = RwSignal::new(false);
    let control = RwSignal::new(0usize);
    let query = RwSignal::new(String::new());
    let sort = RwSignal::new(Sort::Original);
    let news_reversed = RwSignal::new(false);
    let players = Memo::new(move |_| directory(top.get(), control.get(), &query.get(), sort.get()));
    let cycle_sort = move |_| {
        sort.update(|s| {
            *s = match s {
                Sort::Original => Sort::Highest,
                Sort::Highest => Sort::Lowest,
                Sort::Lowest => Sort::Original,
            }
        });
    };
    let news_items = [false, true, false, false];

    view! {
        <main class="mx-auto max-w-[1240px] px-3 pb-5 md:px-0">
            <SiteHeader/>
            <section aria-labelledby="community-news-title" class="mt-8">
                <div class="flex h-8 items-center justify-between">
                    <h1 id="community-news-title" class="text-h3 text-heading">"News"</h1>
                    <button type="button" aria-label="Reverse news order" on:click=move |_| news_reversed.update(|value| *value = !*value)
                        class="grid h-[32px] w-[32px] min-h-[32px] min-w-[32px] cursor-pointer place-items-center rounded-lg border border-border hover:bg-muted"
                        class:rotate-180=move || news_reversed.get()>
                        <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/>
                        </svg>
                    </button>
                </div>
                <div class="mt-3 flex gap-3 overflow-x-auto pb-1" style="scrollbar-width:none; -ms-overflow-style:none;">
                    {move || {
                        let mut items = news_items.to_vec();
                        if news_reversed.get() { items.reverse(); }
                        items.into_iter().map(|is_discord| {
                            if is_discord { view! { <DiscordCard/> }.into_any() }
                            else { view! { <TeamCupCard/> }.into_any() }
                        }).collect_view()
                    }}
                </div>
            </section>
            <section id="players" aria-labelledby="community-players-title" class="mt-7 text-p-base-thick">
                <h2 id="community-players-title" class="h-8 text-h3 text-heading">"Players"</h2>
                <div class="mt-2 flex h-[36px] items-center justify-between gap-2">
                    <label class="relative flex min-w-0 flex-1 items-center gap-2" hidden=move || top.get()>
                        <svg class="size-6 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                            <circle cx="11" cy="11" r="8"/><path d="m17 17 4 4"/>
                        </svg>
                        <Input r#type=InputType::Search bind_value=query attr:aria-label="Search by name" placeholder="Search by name..."
                            class="peer h-8 min-w-0 flex-1 rounded-[6px] border-0 bg-transparent px-0 py-0 text-p-base-thick shadow-none placeholder:text-foreground dark:bg-transparent max-[374px]:placeholder:text-transparent"/>
                        <span aria-hidden="true" class="pointer-events-none absolute left-8 hidden max-[374px]:peer-placeholder-shown:block">"Search"</span>
                    </label>
                    <button hidden=move || top.get() aria-label="Sort online players by rating"
                        class="grid h-[32px] w-[32px] min-h-[32px] min-w-[32px] shrink-0 cursor-pointer place-items-center rounded-lg border border-border hover:bg-muted"
                        class:bg-muted=move || sort.get()!=Sort::Original on:click=cycle_sort>
                        <svg class="size-4" class:rotate-180=move || sort.get()==Sort::Lowest viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/>
                        </svg>
                    </button>
                    <div hidden=move || !top.get() class="shrink-0">
                        <DropdownMenu native=true>
                            <DropdownMenuTrigger attr:aria-label="Time control" class="h-[32px] min-h-[32px] min-w-20 cursor-pointer gap-1 rounded-[8px] border-border bg-transparent px-[5px] py-0 text-p-base-thick">
                                {move || TIME_CONTROLS[control.get()]}
                                <icons::ChevronDown size=24 attr:class="size-6"/>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent class="ranking-menu bg-background text-foreground">
                                <DropdownMenuRadioGroup value=control>
                                    {TIME_CONTROLS.into_iter().enumerate().map(|(i,label)| view! {
                                        <DropdownMenuRadioItem value=i>{label}</DropdownMenuRadioItem>
                                    }).collect_view()}
                                </DropdownMenuRadioGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                    <div class="grid h-[32px] w-[113px] shrink-0 grid-cols-[47px_62px] rounded-[8px] border-0 bg-transparent p-0.5 ring-1 ring-border" role="group" aria-label="Player list">
                        {[(true,"Top"),(false,"Online")].map(|(ranked,label)| view! {
                            <button type="button" class="h-7 cursor-pointer rounded-[6px] px-2.5 aria-pressed:bg-primary aria-pressed:text-primary-foreground"
                                aria-pressed=move || (top.get()==ranked).to_string()
                                on:click=move |_| top.set(ranked)>{label}</button>
                        }).collect_view()}
                    </div>
                </div>
                <ol class="mt-3 border-t border-border" aria-live="polite">
                    {move || {
                        let ranked = top.get();
                        players.get().into_iter().enumerate().map(|(i,p)| view! {
                            <li class="flex min-h-[52px] items-center gap-2 border-b border-border py-2">
                                <img class="size-9 shrink-0 rounded-full" src=format!("assets/home/player{}.png",p.avatar) alt=""/>
                                <span class="mr-auto min-w-0 truncate">{p.name}</span>
                                <span>{p.rating}</span>
                                {ranked.then(|| view! {<span class="grid size-8 shrink-0 place-items-center rounded-lg border border-border">{i+1}</span>})}
                            </li>
                        }).collect_view()
                    }}
                </ol>
                {move || players.with(Vec::is_empty).then(|| view! {<p class="py-6 text-center text-muted-foreground">"No players found."</p>})}
            </section>
        </main>
    }
}
