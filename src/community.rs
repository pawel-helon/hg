use crate::sample::{COMMUNITY, Player};
use hg::ui::pagination::PaginationNav;
use leptos::prelude::*;

const PAGE_SIZE: usize = 10;
const CONTROL: &str = "grid size-9 cursor-pointer place-items-center rounded-[10px] border hover:bg-muted disabled:cursor-default disabled:opacity-40";

#[component]
fn DiscordCard() -> impl IntoView {
    view! {
        <a href="https://discord.com/invite/djdQZPFa7E" target="_blank" rel="noopener noreferrer"
            aria-label="Join Discord Community (opens in a new tab)"
            class="group relative block h-[217px] overflow-hidden rounded-[6px] bg-[#5321ed] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring">
            <img class="absolute inset-0 size-full object-cover object-right" src="assets/community/discord-scene.svg" alt=""/>
            <div class="absolute inset-0 hidden bg-linear-to-r from-[#4821da] via-[#4821da]/70 to-transparent min-[500px]:block"></div>
            <img class="absolute top-[17px] left-3 w-[124px]" src="assets/community/discord.svg" alt="Discord"/>
            <div class="absolute top-[72px] left-3">
                <h2 class="w-[166px] text-h3">"Join Discord Community"</h2>
                <div class="mt-2 flex gap-2 text-caption text-background">
                    <span class="flex h-6 items-center gap-1.5 rounded-full bg-white pr-2.5 pl-[7px]">
                        <span class="size-2 rounded-full bg-[#23a559]"></span>"45 online"
                    </span>
                    <span class="flex h-6 items-center rounded-full bg-white px-2.5">"366 members"</span>
                </div>
            </div>
            <span class="absolute right-3 bottom-3 grid h-8 w-[138px] place-items-center rounded-[10px] bg-white text-p-base-thick text-background shadow-md group-hover:bg-zinc-100">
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

fn directory(top: bool, blitz: bool, query: &str, sort: Sort) -> Vec<Player> {
    let search = query.trim().to_lowercase();
    let mut players: Vec<_> = COMMUNITY
        .iter()
        .copied()
        .filter(|(p, _, _)| top || p.name.to_lowercase().contains(&search))
        .map(|(mut p, bullet, blitz_rating)| {
            if top {
                p.rating = if blitz { blitz_rating } else { bullet };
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
    let blitz = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let sort = RwSignal::new(Sort::Original);
    let page = RwSignal::new(0usize);
    let players = Memo::new(move |_| directory(top.get(), blitz.get(), &query.get(), sort.get()));
    let switch = move |ranked| {
        top.set(ranked);
        page.set(0);
    };
    let cycle_sort = move |_| {
        sort.update(|s| {
            *s = match s {
                Sort::Original => Sort::Highest,
                Sort::Highest => Sort::Lowest,
                Sort::Lowest => Sort::Original,
            }
        });
        page.set(0);
    };
    view! {
        <main class="mx-auto max-w-3xl px-3 pb-5">
            <header class="mb-8 flex h-16 items-center">
                <a href="?" aria-label="HG Home"><img class="size-10" src="assets/logo.svg" alt=""/></a>
                <h1 class="sr-only">"Community"</h1>
            </header>
            <DiscordCard/>
            <section aria-label="Players" class="mt-8 text-p-base-thick">
                <div class="flex h-8 items-center justify-end gap-2">
                    <label class="relative flex min-w-0 flex-1 items-center gap-2" hidden=move || top.get()>
                        <svg class="size-6 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                            <circle cx="11" cy="11" r="8"/><path d="m17 17 4 4"/>
                        </svg>
                        <input type="search" aria-label="Search by name" placeholder="Search by name..."
                            class="peer min-w-0 flex-1 bg-transparent placeholder:text-foreground focus-visible:outline-ring max-[374px]:placeholder:text-transparent"
                            on:input=move |ev| {query.set(event_target_value(&ev));page.set(0);}/>
                        <span aria-hidden="true" class="pointer-events-none absolute left-8 hidden max-[374px]:peer-placeholder-shown:block">"Search"</span>
                    </label>
                    <button hidden=move || top.get() aria-label="Sort online players by rating"
                        class="grid size-8 shrink-0 cursor-pointer place-items-center rounded-lg border hover:bg-muted"
                        class:bg-muted=move || sort.get()!=Sort::Original on:click=cycle_sort>
                        <svg class="size-4" class:rotate-180=move || sort.get()==Sort::Lowest viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
                            <path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/>
                        </svg>
                    </button>
                    <label hidden=move || !top.get() class="relative">
                        <select aria-label="Time control" class="h-8 w-20 cursor-pointer appearance-none rounded-lg border bg-background pl-1.5"
                            on:change=move |ev| {blitz.set(event_target_value(&ev)=="blitz");page.set(0);}>
                            <option value="bullet">"Bullet"</option>
                            <option value="blitz">"Blitz"</option>
                        </select>
                        <icons::ChevronDown size=22 attr:class="pointer-events-none absolute top-1 right-1.5"/>
                    </label>
                    <div class="grid h-8 w-[113px] shrink-0 grid-cols-[43px_66px] rounded-md border p-px" role="group" aria-label="Player list">
                        {[(true,"Top"),(false,"Online")].map(|(ranked,label)| view! {
                            <button class="cursor-pointer rounded-[6px] aria-pressed:bg-primary"
                                aria-pressed=move || (top.get()==ranked).to_string()
                                on:click=move |_| switch(ranked)>{label}</button>
                        }).collect_view()}
                    </div>
                </div>
                <ol class="mt-2 border-t" class:mt-3=move || top.get() aria-live="polite">
                    {move || {
                        let start = page.get()*PAGE_SIZE;
                        let ranked = top.get();
                        players.get().into_iter().enumerate().skip(start).take(PAGE_SIZE).map(|(i,p)| view! {
                            <li class="flex items-center gap-2 border-b py-2">
                                {ranked.then(|| view! {<span class="grid size-8 place-items-center rounded-lg border">{i+1}</span>})}
                                <img class=if ranked && i==0 {"size-8 rounded-full"} else {"size-9 rounded-full"}
                                    src=format!("assets/home/player{}.png",p.avatar) alt=""/>
                                <span class="mr-auto">{p.name}</span>{p.rating}
                            </li>
                        }).collect_view()
                    }}
                </ol>
                {move || players.with(Vec::is_empty).then(|| view! {<p class="py-6 text-center text-muted-foreground">"No players found."</p>})}
                <PaginationNav class="mt-2 justify-end gap-2" attr:aria-label="Player pages">
                    <button class=CONTROL aria-label="Previous players" disabled=move || page.get()==0
                        on:click=move |_| page.update(|p| *p=p.saturating_sub(1))><icons::ChevronLeft size=16/></button>
                    <button class=CONTROL aria-label="Next players" disabled=move || { (page.get()+1)*PAGE_SIZE >= players.with(Vec::len) }
                        on:click=move |_| page.update(|p| *p+=1)><icons::ChevronRight size=16/></button>
                </PaginationNav>
            </section>
        </main>
    }
}
