use super::clock_icon::ClockIcon;
use super::create::{self, CreateGame, LOCAL_PLAYER};
use crate::sample::*;
use std::cmp::Ordering;
use hg::ui::{
    button::{Button, ButtonVariant},
    carousel::*,
    dropdown_menu::{DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuTrigger},
    pagination::PaginationNav,
    popover::{Popover, PopoverAlign, PopoverContent, PopoverDescription, PopoverTrigger},
    sheet::{SHEET_ACTION, SHEET_CANCEL, SheetBody, SheetDescription, SheetHeader, SheetTitle},
};
use leptos::prelude::*;

const CONTROL: &str = "grid size-8 cursor-pointer place-items-center rounded-lg border hover:bg-muted disabled:cursor-default disabled:opacity-40";
const CHIP: &str = "inline-flex h-8 items-center gap-1.5 rounded-full border-0 bg-muted px-2.5 py-0 text-p-small-thick text-foreground hover:bg-muted hover:text-foreground max-[360px]:px-1.5";

#[derive(Clone, Copy, PartialEq)]
struct ChallengeFilters {
    full: bool,
    basic: bool,
    rated: bool,
    casual: bool,
    one_two: bool,
    three_three: bool,
    five_four: bool,
    ten_ten: bool,
    twenty_twenty: bool,
    custom: bool,
    opponent_under_1000: bool,
    opponent_1000_1500: bool,
    opponent_1500_2000: bool,
    opponent_over_2000: bool,
    only_friends: bool,
}

impl Default for ChallengeFilters {
    fn default() -> Self {
        Self {
            full: true,
            basic: true,
            rated: true,
            casual: true,
            one_two: true,
            three_three: true,
            five_four: true,
            ten_ten: true,
            twenty_twenty: true,
            custom: true,
            opponent_under_1000: true,
            opponent_1000_1500: true,
            opponent_1500_2000: true,
            opponent_over_2000: true,
            only_friends: false,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Challenge(Challenge),
}
#[derive(Clone, Copy)]
struct Overlay {
    node: NodeRef<leptos::html::Dialog>,
    panel: RwSignal<Panel>,
}
impl Overlay {
    fn open(self, p: Panel) {
        self.panel.set(p);
        if let Some(d) = self.node.get() {
            let _ = d.show_modal();
        }
    }
    fn close(self) {
        if let Some(d) = self.node.get() {
            d.close();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
struct ChallengeSort {
    created: Option<bool>,
    time: Option<bool>,
    rating: Option<bool>,
    rated_first: bool,
    full_first: bool,
}

#[derive(Clone, Copy)]
enum SortKey {
    Created,
    Time,
    Rating,
}

fn cycle_direction(direction: &mut Option<bool>) {
    *direction = match *direction {
        None => Some(true),
        Some(true) => Some(false),
        Some(false) => None,
    };
}

fn sort_key_toggle(sort: RwSignal<ChallengeSort>, page: RwSignal<usize>, key: SortKey) -> Callback<()> {
    Callback::new(move |_| {
        sort.update(|state| match key {
            SortKey::Created => cycle_direction(&mut state.created),
            SortKey::Time => cycle_direction(&mut state.time),
            SortKey::Rating => cycle_direction(&mut state.rating),
        });
        page.set(0);
    })
}

fn compare_sort_value<T: Ord>(left: T, right: T, descending: bool) -> Ordering {
    let order = left.cmp(&right);
    if descending { order.reverse() } else { order }
}

fn challenge_time_key(clock: &str) -> u32 {
    let Some((minutes, increment)) = clock.split_once('+') else {
        return u32::MAX;
    };
    minutes.parse::<u32>().unwrap_or(0) * 60 + increment.parse::<u32>().unwrap_or(0)
}

#[component]
fn SortMenuOption(
    label: &'static str,
    indicator: Signal<u8>,
    on_select: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="menuitemcheckbox"
            aria-checked=move || (indicator.get() != 0).to_string()
            class="mx-1 flex h-7 w-[calc(100%-0.5rem)] cursor-pointer items-center gap-2 rounded-[6px] px-2 text-left text-p-small-thick transition-colors hover:bg-muted"
            on:click=move |_| on_select.run(())
        >
            <span>{label}</span>
            <span class="ml-auto grid size-4 place-items-center">
                {move || match indicator.get() {
                    1 => view! { <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 3v10m0 0-4-4m4 4 4-4"/></svg> }.into_any(),
                    2 => view! { <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 13V3m0 0L4 7m4-4 4 4"/></svg> }.into_any(),
                    3 => view! { <icons::Check size=16/> }.into_any(),
                    _ => view! { <span class="hidden"></span> }.into_any(),
                }}
            </span>
        </button>
    }
}

#[component]
fn SortMenu(sort: RwSignal<ChallengeSort>, page: RwSignal<usize>) -> impl IntoView {
    let toggle_rated = Callback::new(move |_| {
        sort.update(|state| state.rated_first = !state.rated_first);
        page.set(0);
    });
    let toggle_full = Callback::new(move |_| {
        sort.update(|state| state.full_first = !state.full_first);
        page.set(0);
    });

    view! {
        <DropdownMenu align=DropdownMenuAlign::End>
            <DropdownMenuTrigger
                class="grid size-8 cursor-pointer place-items-center rounded-lg border hover:bg-muted"
                attr:aria-label="Sort challenges"
            >
                <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/></svg>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-[192px] rounded-[6px] border border-border bg-background p-0 text-foreground shadow-[0_4px_4px_rgb(0_0_0/0.25)]">
                <div role="menu" aria-label="Challenge sorting">
                    <div role="presentation" class="border-b border-border px-3 py-2.5 text-p-base-thick">"Sorting"</div>
                    <div class="py-1">
                        <SortMenuOption label="Game created" indicator=Signal::derive(move || match sort.get().created { Some(true) => 1, Some(false) => 2, None => 0 }) on_select=sort_key_toggle(sort, page, SortKey::Created)/>
                        <SortMenuOption label="Game time" indicator=Signal::derive(move || match sort.get().time { Some(true) => 1, Some(false) => 2, None => 0 }) on_select=sort_key_toggle(sort, page, SortKey::Time)/>
                        <SortMenuOption label="Opponent rating" indicator=Signal::derive(move || match sort.get().rating { Some(true) => 1, Some(false) => 2, None => 0 }) on_select=sort_key_toggle(sort, page, SortKey::Rating)/>
                        <SortMenuOption label="Rated first" indicator=Signal::derive(move || if sort.get().rated_first { 3 } else { 0 }) on_select=toggle_rated/>
                        <SortMenuOption label="Full first" indicator=Signal::derive(move || if sort.get().full_first { 3 } else { 0 }) on_select=toggle_full/>
                    </div>
                </div>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn Sort(descending: RwSignal<Option<bool>>, label: &'static str) -> impl IntoView {
    let cycle = Callback::new(move |()| {
        descending.update(|value| {
            *value = match value {
                None => Some(true),
                Some(true) => Some(false),
                Some(false) => None,
            }
        });
    });
    view! {
        <button class=CONTROL aria-label=label on:click=move |_| cycle.run(())>
            <svg class="size-4" class:rotate-180=move || descending.get() == Some(false) viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/></svg>
        </button>
    }
}

#[component]
fn FilterMenuOption(
    label: &'static str,
    selected: Signal<bool>,
    on_toggle: Callback<()>,
    #[prop(optional)] clock: Option<&'static str>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="menuitemcheckbox"
            aria-checked=move || selected.get().to_string()
            class="mx-1 flex h-7 w-[calc(100%-0.5rem)] cursor-pointer items-center gap-2 rounded-[6px] px-2 text-left text-p-small-thick transition-colors hover:bg-muted"
            on:click=move |_| on_toggle.run(())
        >
            {clock.map(|clock| view! { <ClockIcon clock=clock class="size-3"/> })}
            <span>{label}</span>
            <span class="ml-auto grid size-4 place-items-center">
                {move || selected.get().then(|| view! { <icons::Check size=16/> })}
            </span>
        </button>
    }
}

fn toggle_filter(
    filters: RwSignal<ChallengeFilters>,
    page: RwSignal<usize>,
    update: fn(&mut ChallengeFilters),
) -> Callback<()> {
    Callback::new(move |_| {
        filters.update(update);
        page.set(0);
    })
}

#[component]
fn FilterMenu(filters: RwSignal<ChallengeFilters>, page: RwSignal<usize>) -> impl IntoView {
    view! {
        <DropdownMenu align=DropdownMenuAlign::End>
            <DropdownMenuTrigger
                class="grid size-8 cursor-pointer place-items-center rounded-lg border hover:bg-muted"
                attr:aria-label="Filter challenges"
            >
                <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" aria-hidden="true">
                    <path d="M1.5 2h13v1L9 9v5l-2-1V9L1.5 3Z"/>
                </svg>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-[192px] max-h-[calc(100vh-2rem)] overflow-y-auto rounded-[6px] border border-border bg-background p-0 text-foreground shadow-[0_4px_4px_rgb(0_0_0/0.25)]">
                <div role="menu" aria-label="Challenge filters">
                <div role="presentation" class="border-b border-border px-3 py-2.5 text-p-base-thick">"Filtering"</div>

                <section role="group" aria-label="Variant" class="border-b border-border pb-1">
                    <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"VARIANT"</h3>
                    <FilterMenuOption label="Basic" selected=Signal::derive(move || filters.get().basic) on_toggle=toggle_filter(filters, page, |state| state.basic = !state.basic)/>
                    <FilterMenuOption label="Full" selected=Signal::derive(move || filters.get().full) on_toggle=toggle_filter(filters, page, |state| state.full = !state.full)/>
                </section>

                <section role="group" aria-label="Mode" class="border-b border-border pb-1">
                    <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"MODE"</h3>
                    <FilterMenuOption label="Rated" selected=Signal::derive(move || filters.get().rated) on_toggle=toggle_filter(filters, page, |state| state.rated = !state.rated)/>
                    <FilterMenuOption label="Casual" selected=Signal::derive(move || filters.get().casual) on_toggle=toggle_filter(filters, page, |state| state.casual = !state.casual)/>
                </section>

                <section role="group" aria-label="Time" class="border-b border-border pb-1">
                    <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"TIME"</h3>
                    <FilterMenuOption label="1+2" selected=Signal::derive(move || filters.get().one_two) on_toggle=toggle_filter(filters, page, |state| state.one_two = !state.one_two) clock="1+2"/>
                    <FilterMenuOption label="3+3" selected=Signal::derive(move || filters.get().three_three) on_toggle=toggle_filter(filters, page, |state| state.three_three = !state.three_three) clock="3+3"/>
                    <FilterMenuOption label="5+4" selected=Signal::derive(move || filters.get().five_four) on_toggle=toggle_filter(filters, page, |state| state.five_four = !state.five_four) clock="5+4"/>
                    <FilterMenuOption label="10+10" selected=Signal::derive(move || filters.get().ten_ten) on_toggle=toggle_filter(filters, page, |state| state.ten_ten = !state.ten_ten) clock="10+10"/>
                    <FilterMenuOption label="20+20" selected=Signal::derive(move || filters.get().twenty_twenty) on_toggle=toggle_filter(filters, page, |state| state.twenty_twenty = !state.twenty_twenty) clock="20+20"/>
                    <FilterMenuOption label="Custom" selected=Signal::derive(move || filters.get().custom) on_toggle=toggle_filter(filters, page, |state| state.custom = !state.custom)/>
                </section>

                <section role="group" aria-label="Friends" class="border-b border-border py-1">
                    <FilterMenuOption label="Only friends" selected=Signal::derive(move || filters.get().only_friends) on_toggle=toggle_filter(filters, page, |state| state.only_friends = !state.only_friends)/>
                </section>

                <section role="group" aria-label="Opponent rating" class="pb-1">
                    <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"OPPONENT RATING"</h3>
                    <FilterMenuOption label="<1000" selected=Signal::derive(move || filters.get().opponent_under_1000) on_toggle=toggle_filter(filters, page, |state| state.opponent_under_1000 = !state.opponent_under_1000)/>
                    <FilterMenuOption label="1000–1500" selected=Signal::derive(move || filters.get().opponent_1000_1500) on_toggle=toggle_filter(filters, page, |state| state.opponent_1000_1500 = !state.opponent_1000_1500)/>
                    <FilterMenuOption label="1500–2000" selected=Signal::derive(move || filters.get().opponent_1500_2000) on_toggle=toggle_filter(filters, page, |state| state.opponent_1500_2000 = !state.opponent_1500_2000)/>
                    <FilterMenuOption label=">2000" selected=Signal::derive(move || filters.get().opponent_over_2000) on_toggle=toggle_filter(filters, page, |state| state.opponent_over_2000 = !state.opponent_over_2000)/>
                </section>
                </div>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn ChallengeRow(item: Challenge, overlay: Overlay) -> impl IntoView {
    let p = item.player;
    let clock_description = if item.clock == "Custom" {
        "Custom time control.".to_string()
    } else {
        let (minutes, increment) = item.clock.split_once('+').unwrap_or((item.clock, "0"));
        let minute_unit = if minutes == "1" { "minute" } else { "minutes" };
        let second_unit = if increment == "1" { "second" } else { "seconds" };
        format!("{minutes} {minute_unit} + {increment} {second_unit} per move.")
    };
    view! {
    <div class="flex w-full items-center gap-2 rounded-[6px] border p-2 text-p-small-thick hover:bg-background-hover max-[360px]:gap-1">
        <button class="mr-auto flex min-w-0 cursor-pointer items-center gap-2 text-left" on:click=move |_|overlay.open(Panel::Challenge(item))>
            <img class="size-10 rounded-full" src=format!("assets/home/player{}.png",p.avatar) alt=""/>
            <span class="min-w-0"><span class="block truncate">{p.name}</span>{p.rating}</span>
        </button>
        <Popover open_on_hover=true>
            <PopoverTrigger class=CHIP>{item.variant()}</PopoverTrigger>
            <PopoverContent show_close_button=false>
                <PopoverDescription>{if item.full_variant {
                    "Includes all expansions: Mosquito, Lady Bug, and Pill Bug."
                } else {
                    "No expansions. Play without Mosquito, Lady Bug, or Pill Bug."
                }}</PopoverDescription>
            </PopoverContent>
        </Popover>
        <Popover open_on_hover=true>
            <PopoverTrigger class=CHIP>{item.mode()}</PopoverTrigger>
            <PopoverContent show_close_button=false>
                <PopoverDescription>{if item.rated {
                    "Affects your rating."
                } else {
                    "Doesn't affect your rating."
                }}</PopoverDescription>
            </PopoverContent>
        </Popover>
        <Popover align=PopoverAlign::End open_on_hover=true>
            <PopoverTrigger class=CHIP><ClockIcon clock=item.clock class="size-4"/>{item.clock}</PopoverTrigger>
            <PopoverContent show_close_button=false>
                <PopoverDescription>{clock_description}</PopoverDescription>
            </PopoverContent>
        </Popover>
    </div>}
}

#[component]
fn Board(game: Game) -> impl IntoView {
    // Scale each original image to the crop used in Figma's 220px game frame.
    let crop = match game.board {
        0 => "absolute max-w-none w-[123.39%] -left-[7.76%] -top-[1.29%]",
        1 => "absolute max-w-none w-[104.69%] -left-[2.82%] -top-[7.2%]",
        _ => "absolute max-w-none w-[159.02%] -left-[28.02%] -top-[28.02%]",
    };
    view! {
    <div class="relative aspect-square overflow-hidden rounded-[6px] border bg-[#2b221e]">
    <img src=format!("assets/home/board{}.png",game.board) class=crop alt="Game board"/>
    <div class="absolute inset-0 bg-linear-to-b from-black/70 via-transparent to-black/80"></div>
    </div>
    <div class="mt-1 text-p-small-thin">{game.players.map(|p|view!{<div class="flex justify-between"><span>{p.name}</span>{p.rating}</div>}).collect_view()}</div>
    }
}

#[component]
pub fn Home() -> impl IntoView {
    let items = RwSignal::new(challenges());
    let overlay = Overlay {
        node: NodeRef::new(),
        panel: RwSignal::new(Panel::Challenge(items.get()[0])),
    };
    let filters = RwSignal::new(ChallengeFilters::default());
    let sort = RwSignal::new(ChallengeSort::default());
    let game_sort = RwSignal::new(None::<bool>);
    let page = RwSignal::new(0usize);
    let rows = Memo::new(move |_| {
        let mut list = items.get();
        let selected = filters.get();
        list.retain(|challenge| {
            let variant = if challenge.full_variant { selected.full } else { selected.basic };
            let mode = if challenge.rated { selected.rated } else { selected.casual };
            let time = match challenge.clock {
                "1+2" => selected.one_two,
                "3+3" => selected.three_three,
                "5+4" => selected.five_four,
                "10+10" => selected.ten_ten,
                "20+20" => selected.twenty_twenty,
                _ => selected.custom,
            };
            let rating = challenge.player.rating;
            let opponent_rating = if rating < 1000 {
                selected.opponent_under_1000
            } else if rating < 1500 {
                selected.opponent_1000_1500
            } else if rating <= 2000 {
                selected.opponent_1500_2000
            } else {
                selected.opponent_over_2000
            };
            variant && mode && time && opponent_rating && (!selected.only_friends || challenge.friend)
        });
        let sort_state = sort.get();
        list.sort_by(|left, right| {
            let mut order = Ordering::Equal;
            if sort_state.rated_first {
                order = right.rated.cmp(&left.rated);
            }
            if order == Ordering::Equal && sort_state.full_first {
                order = right.full_variant.cmp(&left.full_variant);
            }
            if order == Ordering::Equal {
                if let Some(descending) = sort_state.created {
                    order = compare_sort_value(left.created_order, right.created_order, descending);
                }
            }
            if order == Ordering::Equal {
                if let Some(descending) = sort_state.time {
                    order = compare_sort_value(challenge_time_key(left.clock), challenge_time_key(right.clock), descending);
                }
            }
            if order == Ordering::Equal {
                if let Some(descending) = sort_state.rating {
                    order = compare_sort_value(left.player.rating, right.player.rating, descending);
                }
            }
            order
        });
        list
    });
    let last = move || rows.get().len().saturating_sub(1) / 5;
    let current = move || page.get().min(last());
    let publish = Callback::new(move |challenge: Challenge| {
        items.update(|list| {
            let created_order = list.iter().map(|item| item.created_order).max().unwrap_or(0) + 1;
            list.retain(|c| c.player != LOCAL_PLAYER);
            let mut challenge = challenge;
            challenge.created_order = created_order;
            list.insert(0, challenge);
        });
        filters.set(ChallengeFilters::default());
        sort.set(ChallengeSort::default());
        page.set(0);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let dialog = overlay.node;
    view! {
    <main class="mx-auto max-w-3xl px-3 pb-16">
    <header class="flex items-start justify-between py-3">
    <a href="?" aria-label="HG Home"><img class="size-10" src="assets/logo.svg" alt=""/></a>
    <Popover align=PopoverAlign::End open_on_hover=true>
        <PopoverTrigger class="w-9 cursor-pointer rounded-[10px] p-0 hover:bg-muted" attr:aria-label="Menu">
            <svg class="size-4" viewBox="0 0 16 16" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"><path d="M3 3h10M3 8h10M3 13h10"/></svg>
        </PopoverTrigger>
        <PopoverContent>
            <PopoverDescription>"This action has been disabled."</PopoverDescription>
        </PopoverContent>
    </Popover>
    </header>
    <section class="mt-2">
    <div class="mb-3 flex items-center gap-2">
    <h1 class="mr-auto pl-[3px] text-h3 text-heading">"Open Challenges"</h1>
    <SortMenu sort page/>
    <FilterMenu filters page/>
    </div>
    <div class="grid gap-2">
    {move||rows.get().into_iter().skip(current()*5).take(5).map(|item|view!{<ChallengeRow item overlay/>}).collect_view()}
    {move||rows.get().is_empty().then_some("No open challenges. Create a game to get started.")}
    </div>
    <PaginationNav class="mt-3 justify-end gap-2" attr:aria-label="Challenge pages">
    <button class=CONTROL class:size-9=true aria-label="Previous page" disabled=move||current()==0 on:click=move |_|page.set(current().saturating_sub(1))><icons::ChevronLeft size=16/></button>
    <button class=CONTROL class:size-9=true aria-label="Next page" disabled=move || { current() >= last() } on:click=move |_|page.set(current()+1)><icons::ChevronRight size=16/></button>
    </PaginationNav>
    </section>
    <section id="games" class="mt-6">
    <div class="mb-3 flex items-center justify-between"><h2 class="text-h3 text-heading">"Live Games"</h2><Sort descending=game_sort label="Sort games by highest player rating"/></div>
    <Carousel class="-mr-3">
    <CarouselContent class="ml-0 gap-3 pr-3">
    {move||{
    let mut list=GAMES.to_vec();
    if let Some(desc)=game_sort.get(){list.sort_by_key(|g|g.players[0].rating.max(g.players[1].rating));if desc{list.reverse();}}
    list.into_iter().map(|game|view!{
    <CarouselItem class="max-w-[220px] basis-[220px] pl-0">
        <Popover open_on_hover=true>
            <PopoverTrigger class="block h-auto w-full cursor-pointer border-0 p-0 text-left hover:bg-transparent">
                <Board game/>
            </PopoverTrigger>
            <PopoverContent>
                <PopoverDescription>"This action has been disabled."</PopoverDescription>
            </PopoverContent>
        </Popover>
    </CarouselItem>
    }).collect_view()
    }}
    </CarouselContent>
    <CarouselPrevious class="left-2 hidden md:flex disabled:hidden"/><CarouselNext class="right-5 hidden md:flex disabled:hidden"/>
    </Carousel>
    </section>
    <CreateGame publish existing=Signal::derive(move || items.with(|list| list.iter().any(|c| c.player == LOCAL_PLAYER)))/>
    </main>
    <dialog node_ref=dialog aria-labelledby="sheet-title" class="bottom-sheet fixed inset-x-0 top-auto bottom-0 my-0 max-h-[90dvh] backdrop:bg-black/60 backdrop:backdrop-blur-sm">
    <SheetHeader>
    <SheetTitle attr:id="sheet-title">"Challenge"</SheetTitle>
    <button class="sheet-dismiss" aria-label="Close" on:click=move |_|overlay.close()><icons::X size=16/></button>
    </SheetHeader>
    <SheetBody>
    {move||match overlay.panel.get(){
    Panel::Challenge(item) if item.player==LOCAL_PLAYER =>view!{
        <p>{format!("Full Â· {} Â· {} Â· Opponent rating Â±{}",item.mode(),item.clock,item.rating_range.unwrap_or(500))}</p>
        <Button class=SHEET_ACTION variant=ButtonVariant::Outline on:click=move |_| {
            items.update(|list| list.retain(|c| c.player!=LOCAL_PLAYER));
            overlay.close();
        }>"Withdraw challenge"</Button>
    }.into_any(),
    Panel::Challenge(item)=>view!{
    <SheetDescription>{format!("Accept challenge from {}?",item.player.name)}</SheetDescription>
    <div class="flex items-center gap-2 p-2">
        <img class="size-8 rounded-full" alt="" src=format!("assets/home/player{}.png",item.player.avatar)/>
        <p class="text-p-small-thick">{format!("{} â€˘ Full â€˘ {} â€˘ {}",item.player.rating,item.mode(),item.clock)}</p>
    </div>
    <div class="grid gap-2">
    <Button variant=ButtonVariant::Outline class=SHEET_CANCEL on:click=move |_|overlay.close()>"Cancel"</Button>
    <create::Unavailable label="Accept" primary=true/>
    </div>}.into_any(),
    }}
    </SheetBody>
    </dialog>
    }
}
