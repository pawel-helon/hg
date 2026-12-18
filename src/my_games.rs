use crate::home::{BlackClockIcon, BoardThumbnail, ClockIcon};
use crate::navigation::SiteHeader;
use crate::sample::Player;
use hg::ui::{
    chip::{Chip, ChipSize},
    popover::{Popover, PopoverContent, PopoverDescription, PopoverTrigger},
};
use leptos::prelude::*;

const JEWDOKA: Player = Player { name: "Jewdoka", rating: 2200, avatar: 0 };
const RINGERSOL: Player = Player { name: "Ringersol", rating: 2200, avatar: 0 };
const HAPPY_KIWI: Player = Player { name: "HappyKiwi", rating: 2200, avatar: 3 };

#[derive(Clone, Copy)]
enum Outcome {
    Finished(Option<i8>),
    InProgress(&'static str),
}

#[derive(Clone, Copy)]
struct SavedGame {
    opponent: Player,
    tournament: bool,
    time_control: &'static str,
    outcome: Outcome,
    online: bool,
}

const TODAY: [SavedGame; 3] = [
    SavedGame { opponent: HAPPY_KIWI, tournament: false, time_control: "5+4", outcome: Outcome::InProgress("2 min 23 sec"), online: true },
    SavedGame { opponent: JEWDOKA, tournament: false, time_control: "5+4", outcome: Outcome::Finished(Some(8)), online: false },
    SavedGame { opponent: RINGERSOL, tournament: true, time_control: "5+4", outcome: Outcome::Finished(None), online: false },
];

const YESTERDAY: [SavedGame; 2] = [
    SavedGame { opponent: JEWDOKA, tournament: false, time_control: "5+4", outcome: Outcome::Finished(Some(8)), online: false },
    SavedGame { opponent: RINGERSOL, tournament: true, time_control: "Correspondence", outcome: Outcome::Finished(None), online: false },
];

const OLDER: [SavedGame; 1] = [
    SavedGame { opponent: RINGERSOL, tournament: true, time_control: "5+4", outcome: Outcome::Finished(None), online: false },
];

#[component]
fn DisabledAction(children: Children, label: &'static str, #[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <Popover open_on_hover=true>
            <PopoverTrigger class=class attr:aria-label=label>{children()}</PopoverTrigger>
            <PopoverContent show_close_button=false>
                <PopoverDescription>"This action has been disabled."</PopoverDescription>
            </PopoverContent>
        </Popover>
    }
}

#[component]
fn GameStatus(outcome: Outcome) -> impl IntoView {
    match outcome {
        Outcome::Finished(delta) => view! {
            <div class="flex items-center gap-1">
                <Chip size=ChipSize::Small class="bg-[#242426] text-foreground">"Finished"</Chip>
                {delta.map(|value| view! {
                    <Chip size=ChipSize::Small class="gap-1 bg-[#00c853] text-black">
                        <BlackClockIcon clock="1+2" class="size-3"/>
                        {format!("+{value}")}
                    </Chip>
                })}
            </div>
        }.into_any(),
        Outcome::InProgress(time_left) => view! {
            <Chip size=ChipSize::Small class="gap-1 bg-[#b61035] text-white">
                <svg class="size-3" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
                    <circle cx="8" cy="8.5" r="5.5"/><path d="M8 5.5v3l2 1M4 1.5 2.5 3M12 1.5 13.5 3"/>
                </svg>
                {time_left}
            </Chip>
        }.into_any(),
    }
}

#[component]
fn SavedGameCard(game: SavedGame) -> impl IntoView {
    view! {
        <article class="relative h-[180px] overflow-hidden rounded-[6px] border border-border bg-[#0d0b0a]">
            <div class="pointer-events-none absolute left-[50px] -top-[6px] size-[280px]">
                <BoardThumbnail board=1/>
            </div>
            <div class="absolute left-2 top-2 flex items-center gap-2">
                <div class="relative size-10 shrink-0">
                    <img class="size-10 rounded-full" src=format!("assets/home/player{}.png", game.opponent.avatar) alt=""/>
                    {game.online.then(|| view! {<span class="absolute -bottom-0.5 -right-0.5 size-3 rounded-full border border-background bg-[#00c853]" aria-label="Online"></span>})}
                </div>
                <span class="min-w-0 text-p-small-thick leading-4">
                    <span class="block truncate">{game.opponent.name}</span>
                    {game.opponent.rating}
                </span>
            </div>
            <div class="absolute right-2 top-2"><GameStatus outcome=game.outcome/></div>
            <div class="absolute inset-x-2 bottom-2 flex items-center gap-1">
                <Chip size=ChipSize::Small>"Full"</Chip>
                <Chip size=ChipSize::Small>{if game.tournament { "Tournament" } else { "Rated" }}</Chip>
                <Chip size=ChipSize::Small class="gap-1">
                    <ClockIcon clock=game.time_control class="size-3"/>
                    {game.time_control}
                </Chip>
            </div>
        </article>
    }
}

#[component]
fn GameGroup(title: &'static str, games: Vec<SavedGame>, first: bool) -> impl IntoView {
    let margin = if first { "mt-2" } else { "mt-6" };
    view! {
        <section class=margin aria-label=title>
            <h2 class="text-p-base-thick text-heading">{title}</h2>
            <div class="mt-2 grid gap-2">
                {games.into_iter().map(|game| view! { <SavedGameCard game/> }).collect_view()}
            </div>
        </section>
    }
}

#[component]
pub fn MyGames() -> impl IntoView {
    view! {
        <main class="mx-auto max-w-3xl px-3 pb-16">
            <SiteHeader/>
            <div class="mt-8 flex h-9 items-center gap-2">
                <h1 class="mr-auto text-h3 text-heading">"My Games"</h1>
                <DisabledAction label="Table or list view" class="grid h-8 w-[103px] grid-cols-[55px_42px] cursor-pointer rounded-[8px] border-0 bg-transparent p-0.5 text-p-small-thick ring-1 ring-border">
                    <span class="grid h-7 place-items-center rounded-[6px] px-2.5">"Table"</span>
                    <span class="grid h-7 place-items-center rounded-[6px] bg-primary px-2.5 text-primary-foreground">"List"</span>
                </DisabledAction>
                <DisabledAction label="Sort games" class="grid h-[32px] w-[32px] min-h-[32px] min-w-[32px] cursor-pointer place-items-center rounded-lg border border-border bg-transparent p-0 hover:bg-muted">
                    <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/>
                    </svg>
                </DisabledAction>
                <DisabledAction label="Filter games" class="grid h-[32px] w-[32px] min-h-[32px] min-w-[32px] cursor-pointer place-items-center rounded-lg border border-border bg-transparent p-0 hover:bg-muted">
                    <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M2 3h12l-4.5 5.2v4.1l-3 1.6V8.2z"/>
                    </svg>
                </DisabledAction>
            </div>
            <GameGroup title="Today" games=TODAY.to_vec() first=true/>
            <GameGroup title="Yesterday" games=YESTERDAY.to_vec() first=false/>
            <GameGroup title="16.12.2026" games=OLDER.to_vec() first=false/>
        </main>
    }
}
