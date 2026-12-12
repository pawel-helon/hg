use crate::sample::{COMMUNITY, Player, TIME_CONTROLS};
use hg::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use hg::ui::input::{Input, InputType};
use leptos::prelude::*;

#[component]
fn DiscordCard() -> impl IntoView {
    view! {
        <a href="https://discord.com/invite/6xSHDuxv3" target="_blank" rel="noopener noreferrer"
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
    view! {
        <main class="mx-auto max-w-3xl px-3 pb-5">
            <header class="mb-8 flex h-16 items-center">
                <a href="?" aria-label="HG Home"><img class="size-10" src="assets/logo.svg" alt=""/></a>
                <h1 class="sr-only">"Community"</h1>
            </header>
            <DiscordCard/>
            <section aria-label="Players" class="mt-8 text-p-base-thick">
                <div class="flex items-center justify-between gap-2" class:h-9=move || top.get() class:h-8=move || !top.get()>
                    <label class="relative flex min-w-0 flex-1 items-center gap-2" hidden=move || top.get()>
                        <svg class="size-6 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                            <circle cx="11" cy="11" r="8"/><path d="m17 17 4 4"/>
                        </svg>
                        <Input r#type=InputType::Search bind_value=query attr:aria-label="Search by name" placeholder="Search by name..."
                            class="peer h-8 min-w-0 flex-1 rounded-[6px] border-0 bg-transparent px-0 py-0 text-p-base-thick shadow-none placeholder:text-foreground dark:bg-transparent max-[374px]:placeholder:text-transparent"/>
                        <span aria-hidden="true" class="pointer-events-none absolute left-8 hidden max-[374px]:peer-placeholder-shown:block">"Search"</span>
                    </label>
                    <button hidden=move || top.get() aria-label="Sort online players by rating"
                        class="grid size-8 shrink-0 cursor-pointer place-items-center rounded-lg border hover:bg-muted"
                        class:bg-muted=move || sort.get()!=Sort::Original on:click=cycle_sort>
                        <svg class="size-4" class:rotate-180=move || sort.get()==Sort::Lowest viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
                            <path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/>
                        </svg>
                    </button>
                    <div hidden=move || !top.get()>
                        <DropdownMenu native=true>
                            <DropdownMenuTrigger attr:aria-label="Time control" class="h-8 min-w-20 cursor-pointer gap-1 rounded-[8px] border-border bg-transparent px-[5px] py-0 text-p-base-thick">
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
                    <div class="grid h-8 w-[113px] shrink-0 rounded-[8px] border p-px shadow-[0_4px_4px_#0006]" class=("grid-cols-[47px_62px]",move || top.get()) class=("grid-cols-[43px_66px]",move || !top.get()) role="group" aria-label="Player list">
                        {[(true,"Top"),(false,"Online")].map(|(ranked,label)| view! {
                            <button class="cursor-pointer aria-pressed:rounded-[6px] aria-pressed:bg-primary"
                                aria-pressed=move || (top.get()==ranked).to_string()
                                on:click=move |_| top.set(ranked)>{label}</button>
                        }).collect_view()}
                    </div>
                </div>
                <ol class="mt-2 border-t" aria-live="polite">
                    {move || {
                        let ranked = top.get();
                        players.get().into_iter().enumerate().map(|(i,p)| view! {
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
            </section>
        </main>
    }
}
