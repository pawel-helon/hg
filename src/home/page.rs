use super::clock_icon::ClockIcon;
use super::create::{self, CreateGame, LOCAL_PLAYER};
use crate::sample::*;
use std::cmp::Ordering;
use hg::ui::{
    button::{Button, ButtonVariant},
    carousel::*,
    chip::{Chip, ChipSize},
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
struct LiveGameFilters {
    human_vs_human: bool,
    human_vs_bot: bool,
    bot_vs_bot: bool,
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
    only_friends: bool,
    players_under_1000: bool,
    players_1000_1500: bool,
    players_1500_2000: bool,
    players_over_2000: bool,
}

impl Default for LiveGameFilters {
    fn default() -> Self {
        Self {
            human_vs_human: true,
            human_vs_bot: true,
            bot_vs_bot: true,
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
            only_friends: false,
            players_under_1000: true,
            players_1000_1500: true,
            players_1500_2000: true,
            players_over_2000: true,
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

#[derive(Clone, Copy, PartialEq)]
struct ChallengeSort {
    created: Option<bool>,
    time: Option<bool>,
    rating: Option<bool>,
    rated_first: bool,
    full_first: bool,
}

impl Default for ChallengeSort {
    fn default() -> Self {
        Self {
            created: None,
            time: None,
            rating: None,
            rated_first: true,
            full_first: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct LiveGameSort {
    time: Option<bool>,
    players_rating: Option<bool>,
    rated_first: bool,
    full_first: bool,
    human_vs_human_first: bool,
}

impl Default for LiveGameSort {
    fn default() -> Self {
        Self {
            time: None,
            players_rating: None,
            rated_first: true,
            full_first: true,
            human_vs_human_first: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct OngoingGameSort {
    my_turn_first: bool,
    time_left_first: bool,
    against_human_first: bool,
}

impl Default for OngoingGameSort {
    fn default() -> Self {
        Self {
            my_turn_first: true,
            time_left_first: true,
            against_human_first: true,
        }
    }
}

#[derive(Clone, Copy)]
enum SortKey {
    Created,
    Time,
    Rating,
}

#[derive(Clone, Copy)]
enum LiveGameSortKey {
    Time,
    PlayersRating,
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

fn live_game_sort_toggle(sort: RwSignal<LiveGameSort>, key: LiveGameSortKey) -> Callback<()> {
    Callback::new(move |_| {
        sort.update(|state| match key {
            LiveGameSortKey::Time => cycle_direction(&mut state.time),
            LiveGameSortKey::PlayersRating => cycle_direction(&mut state.players_rating),
        });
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
    let reset_sort = Callback::new(move |_| {
        sort.set(ChallengeSort::default());
        page.set(0);
    });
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
            <DropdownMenuContent class="w-[192px] max-h-[calc(100dvh-2rem)] overflow-y-auto scrollbar-themed rounded-[6px] border border-border bg-background p-0 text-foreground shadow-[0_4px_4px_rgb(0_0_0/0.25)]">
                <div role="menu" aria-label="Challenge sorting">
                    <div class="flex items-center justify-between border-b border-border px-3 py-2 text-p-base-thick">
                        <span>"Sort"</span>
                        <button type="button" class="grid size-6 cursor-pointer place-items-center rounded hover:bg-muted" aria-label="Reset sorting" on:click=move |_| reset_sort.run(())>
                            <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.64 5.64A9 9 0 0 1 20 12M4 12a9 9 0 0 0 14.36 6.36"/></svg>
                        </button>
                    </div>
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
    let reset_filters = Callback::new(move |_| {
        filters.set(ChallengeFilters::default());
        page.set(0);
    });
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
            <DropdownMenuContent class="w-[192px] max-h-[calc(100dvh-2rem)] overflow-y-auto scrollbar-themed rounded-[6px] border border-border bg-background p-0 text-foreground shadow-[0_4px_4px_rgb(0_0_0/0.25)]">
                <div role="menu" aria-label="Challenge filters">
                <div class="flex items-center justify-between border-b border-border px-3 py-2 text-p-base-thick">
                    <span>"Filter"</span>
                    <button type="button" class="grid size-6 cursor-pointer place-items-center rounded hover:bg-muted" aria-label="Reset filters" on:click=move |_| reset_filters.run(())>
                        <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.64 5.64A9 9 0 0 1 20 12M4 12a9 9 0 0 0 14.36 6.36"/></svg>
                    </button>
                </div>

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

fn toggle_live_game_filter(
    filters: RwSignal<LiveGameFilters>,
    page: RwSignal<usize>,
    update: fn(&mut LiveGameFilters),
) -> Callback<()> {
    Callback::new(move |_| {
        filters.update(update);
        page.set(0);
    })
}

#[component]
fn LiveGameFilterGroups(filters: RwSignal<LiveGameFilters>, page: RwSignal<usize>) -> impl IntoView {
    view! {
        <div role="menu" aria-label="Live game filters">
            <section role="group" aria-label="Game type" class="border-b border-border pb-1 pt-1">
                <FilterMenuOption label="Human vs Human" selected=Signal::derive(move || filters.get().human_vs_human) on_toggle=toggle_live_game_filter(filters, page, |state| state.human_vs_human = !state.human_vs_human)/>
                <FilterMenuOption label="Human vs Bot" selected=Signal::derive(move || filters.get().human_vs_bot) on_toggle=toggle_live_game_filter(filters, page, |state| state.human_vs_bot = !state.human_vs_bot)/>
                <FilterMenuOption label="Bot vs Bot" selected=Signal::derive(move || filters.get().bot_vs_bot) on_toggle=toggle_live_game_filter(filters, page, |state| state.bot_vs_bot = !state.bot_vs_bot)/>
            </section>
            <section role="group" aria-label="Variant" class="border-b border-border pb-1">
                <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"VARIANT"</h3>
                <FilterMenuOption label="Basic" selected=Signal::derive(move || filters.get().basic) on_toggle=toggle_live_game_filter(filters, page, |state| state.basic = !state.basic)/>
                <FilterMenuOption label="Full" selected=Signal::derive(move || filters.get().full) on_toggle=toggle_live_game_filter(filters, page, |state| state.full = !state.full)/>
            </section>
            <section role="group" aria-label="Mode" class="border-b border-border pb-1">
                <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"MODE"</h3>
                <FilterMenuOption label="Rated" selected=Signal::derive(move || filters.get().rated) on_toggle=toggle_live_game_filter(filters, page, |state| state.rated = !state.rated)/>
                <FilterMenuOption label="Casual" selected=Signal::derive(move || filters.get().casual) on_toggle=toggle_live_game_filter(filters, page, |state| state.casual = !state.casual)/>
            </section>
            <section role="group" aria-label="Time" class="border-b border-border pb-1">
                <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"TIME"</h3>
                <FilterMenuOption label="1+2" selected=Signal::derive(move || filters.get().one_two) on_toggle=toggle_live_game_filter(filters, page, |state| state.one_two = !state.one_two) clock="1+2"/>
                <FilterMenuOption label="3+3" selected=Signal::derive(move || filters.get().three_three) on_toggle=toggle_live_game_filter(filters, page, |state| state.three_three = !state.three_three) clock="3+3"/>
                <FilterMenuOption label="5+4" selected=Signal::derive(move || filters.get().five_four) on_toggle=toggle_live_game_filter(filters, page, |state| state.five_four = !state.five_four) clock="5+4"/>
                <FilterMenuOption label="10+10" selected=Signal::derive(move || filters.get().ten_ten) on_toggle=toggle_live_game_filter(filters, page, |state| state.ten_ten = !state.ten_ten) clock="10+10"/>
                <FilterMenuOption label="20+20" selected=Signal::derive(move || filters.get().twenty_twenty) on_toggle=toggle_live_game_filter(filters, page, |state| state.twenty_twenty = !state.twenty_twenty) clock="20+20"/>
                <FilterMenuOption label="Custom" selected=Signal::derive(move || filters.get().custom) on_toggle=toggle_live_game_filter(filters, page, |state| state.custom = !state.custom)/>
            </section>
            <section role="group" aria-label="Friends" class="border-b border-border py-1">
                <FilterMenuOption label="Only friends" selected=Signal::derive(move || filters.get().only_friends) on_toggle=toggle_live_game_filter(filters, page, |state| state.only_friends = !state.only_friends)/>
            </section>
            <section role="group" aria-label="Players rating" class="pb-1">
                <h3 role="presentation" class="py-1 text-center text-[9px] font-medium text-subtle">"PLAYERS RATING"</h3>
                <FilterMenuOption label="<1000" selected=Signal::derive(move || filters.get().players_under_1000) on_toggle=toggle_live_game_filter(filters, page, |state| state.players_under_1000 = !state.players_under_1000)/>
                <FilterMenuOption label="1000–1500" selected=Signal::derive(move || filters.get().players_1000_1500) on_toggle=toggle_live_game_filter(filters, page, |state| state.players_1000_1500 = !state.players_1000_1500)/>
                <FilterMenuOption label="1500–2000" selected=Signal::derive(move || filters.get().players_1500_2000) on_toggle=toggle_live_game_filter(filters, page, |state| state.players_1500_2000 = !state.players_1500_2000)/>
                <FilterMenuOption label=">2000" selected=Signal::derive(move || filters.get().players_over_2000) on_toggle=toggle_live_game_filter(filters, page, |state| state.players_over_2000 = !state.players_over_2000)/>
            </section>
        </div>
    }
}

#[component]
fn LiveGameFilterMenu(filters: RwSignal<LiveGameFilters>, page: RwSignal<usize>) -> impl IntoView {
    let reset_filters = Callback::new(move |_| {
        filters.set(LiveGameFilters::default());
        page.set(0);
    });
    view! {
        <DropdownMenu align=DropdownMenuAlign::End>
            <DropdownMenuTrigger class="grid size-8 cursor-pointer place-items-center rounded-lg border hover:bg-muted" attr:aria-label="Filter live games">
                <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" aria-hidden="true"><path d="M1.5 2h13v1L9 9v5l-2-1V9L1.5 3Z"/></svg>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-[192px] max-h-[calc(100dvh-2rem)] overflow-y-auto scrollbar-themed rounded-[6px] border border-border bg-background p-0 text-foreground shadow-[0_4px_4px_rgb(0_0_0/0.25)]">
                <div class="flex items-center justify-between border-b border-border px-3 py-2 text-p-base-thick">
                    <span>"Filter"</span>
                    <button type="button" class="grid size-6 cursor-pointer place-items-center rounded hover:bg-muted" aria-label="Reset live game filters" on:click=move |_| reset_filters.run(())>
                        <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.64 5.64A9 9 0 0 1 20 12M4 12a9 9 0 0 0 14.36 6.36"/></svg>
                    </button>
                </div>
                <LiveGameFilterGroups filters page/>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn LiveGameSortOptions(sort: RwSignal<LiveGameSort>) -> impl IntoView {
    let toggle_rated = Callback::new(move |_| {
        sort.update(|state| state.rated_first = !state.rated_first);
    });
    let toggle_full = Callback::new(move |_| {
        sort.update(|state| state.full_first = !state.full_first);
    });
    let toggle_human = Callback::new(move |_| {
        sort.update(|state| state.human_vs_human_first = !state.human_vs_human_first);
    });
    view! {
        <div class="py-1">
            <SortMenuOption label="Game time" indicator=Signal::derive(move || match sort.get().time { Some(true) => 1, Some(false) => 2, None => 0 }) on_select=live_game_sort_toggle(sort, LiveGameSortKey::Time)/>
            <SortMenuOption label="Players rating" indicator=Signal::derive(move || match sort.get().players_rating { Some(true) => 1, Some(false) => 2, None => 0 }) on_select=live_game_sort_toggle(sort, LiveGameSortKey::PlayersRating)/>
            <SortMenuOption label="Rated first" indicator=Signal::derive(move || if sort.get().rated_first { 3 } else { 0 }) on_select=toggle_rated/>
            <SortMenuOption label="Full first" indicator=Signal::derive(move || if sort.get().full_first { 3 } else { 0 }) on_select=toggle_full/>
            <SortMenuOption label="Human vs Human first" indicator=Signal::derive(move || if sort.get().human_vs_human_first { 3 } else { 0 }) on_select=toggle_human/>
        </div>
    }
}

#[component]
fn LiveGameSortMenu(sort: RwSignal<LiveGameSort>) -> impl IntoView {
    let reset_sort = Callback::new(move |_| sort.set(LiveGameSort::default()));
    view! {
        <DropdownMenu align=DropdownMenuAlign::End>
            <DropdownMenuTrigger class="grid size-8 cursor-pointer place-items-center rounded-lg border hover:bg-muted" attr:aria-label="Sort live games">
                <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/></svg>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-[192px] max-h-[calc(100dvh-2rem)] overflow-y-auto scrollbar-themed rounded-[6px] border border-border bg-background p-0 text-foreground shadow-[0_4px_4px_rgb(0_0_0/0.25)]">
                <div role="menu" aria-label="Live game sorting">
                    <div class="flex items-center justify-between border-b border-border px-3 py-2 text-p-base-thick">
                        <span>"Sort"</span>
                        <button type="button" class="grid size-6 cursor-pointer place-items-center rounded hover:bg-muted" aria-label="Reset live game sorting" on:click=move |_| reset_sort.run(())>
                            <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.64 5.64A9 9 0 0 1 20 12M4 12a9 0 0 0 14.36 6.36"/></svg>
                        </button>
                    </div>
                    <LiveGameSortOptions sort/>
                </div>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn OngoingGameSortMenu(sort: RwSignal<OngoingGameSort>) -> impl IntoView {
    let reset_sort = Callback::new(move |_| {
        sort.set(OngoingGameSort::default());
        leptos::logging::log!("[ongoing-sort] reset to defaults");
    });
    let toggle_my_turn = Callback::new(move |_| {
        sort.update(|state| {
            state.my_turn_first = !state.my_turn_first;
            leptos::logging::log!("[ongoing-sort] my_turn_first={}", state.my_turn_first);
        });
    });
    let toggle_time_left = Callback::new(move |_| {
        sort.update(|state| {
            state.time_left_first = !state.time_left_first;
            leptos::logging::log!("[ongoing-sort] time_left_first={}", state.time_left_first);
        });
    });
    let toggle_human = Callback::new(move |_| {
        sort.update(|state| {
            state.against_human_first = !state.against_human_first;
            leptos::logging::log!("[ongoing-sort] against_human_first={}", state.against_human_first);
        });
    });

    view! {
        <DropdownMenu align=DropdownMenuAlign::End>
            <DropdownMenuTrigger class="grid size-8 cursor-pointer place-items-center rounded-lg border hover:bg-muted" attr:aria-label="Sort ongoing games">
                <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/></svg>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-[192px] max-h-[calc(100dvh-2rem)] overflow-y-auto scrollbar-themed rounded-[6px] border border-border bg-background p-0 text-foreground shadow-[0_4px_4px_rgb(0_0_0/0.25)]">
                <div role="menu" aria-label="Ongoing game sorting">
                    <div class="flex items-center justify-between border-b border-border px-3 py-2 text-p-base-thick">
                        <span>"Sort"</span>
                        <button type="button" class="grid size-6 cursor-pointer place-items-center rounded hover:bg-muted" aria-label="Reset ongoing game sorting" on:click=move |_| reset_sort.run(())>
                            <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.64 5.64A9 9 0 0 1 20 12M4 12a9 9 0 0 0 14.36 6.36"/></svg>
                        </button>
                    </div>
                    <div class="py-1">
                        <SortMenuOption label="My turn first" indicator=Signal::derive(move || if sort.get().my_turn_first { 3 } else { 0 }) on_select=toggle_my_turn/>
                        <SortMenuOption label="Time left" indicator=Signal::derive(move || if sort.get().time_left_first { 3 } else { 0 }) on_select=toggle_time_left/>
                        <SortMenuOption label="Against human first" indicator=Signal::derive(move || if sort.get().against_human_first { 3 } else { 0 }) on_select=toggle_human/>
                    </div>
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
    let [white, black] = game.players;
    view! {
        <div class="relative aspect-square overflow-hidden rounded-[6px] border border-border bg-[#2b221e] text-foreground">
            <img src=format!("assets/home/board{}.png", game.board) class=crop alt="Game board"/>
            <div class="absolute inset-0 bg-linear-to-b from-black/75 via-transparent to-black/80"></div>
            <div class="absolute inset-x-2 top-2 flex items-center justify-between gap-2">
                <div class="flex min-w-0 items-center gap-1">
                    <div class="relative size-8 shrink-0">
                        <img class="size-full rounded-full" src=format!("assets/home/player{}.png", white.avatar) alt=""/>
                        <span
                            class=if game.white_to_move { "absolute -bottom-0.5 -right-0.5 size-3 rounded-full border border-background bg-[#00c853]" } else { "absolute -bottom-0.5 -right-0.5 size-3 rounded-full border border-background bg-[#a51f35]" }
                            role="img"
                            aria-label=if game.white_to_move { "White to move" } else { "White waiting" }
                        ></span>
                    </div>
                    <span class="min-w-0 text-[10px] leading-tight"><span class="block truncate font-semibold">{white.name}</span>{white.rating}</span>
                </div>
                <div class="flex min-w-0 items-center justify-end gap-1 text-right text-[10px] leading-tight">
                    <span class="min-w-0 truncate"><span class="block truncate font-semibold">{black.name}</span>{black.rating}</span>
                    <div class="relative size-8 shrink-0">
                        <img class="size-full rounded-full" src=format!("assets/home/player{}.png", black.avatar) alt=""/>
                        <span
                            class=if game.white_to_move { "absolute -bottom-0.5 -right-0.5 size-3 rounded-full border border-background bg-[#a51f35]" } else { "absolute -bottom-0.5 -right-0.5 size-3 rounded-full border border-background bg-[#00c853]" }
                            role="img"
                            aria-label=if game.white_to_move { "Black waiting" } else { "Black to move" }
                        ></span>
                    </div>
                </div>
            </div>
            <div class="absolute inset-x-2 bottom-2 flex items-center gap-1 text-[10px] font-medium">
                <Chip size=ChipSize::Small>{if game.full_variant { "Full" } else { "Basic" }}</Chip>
                <Chip size=ChipSize::Small>{if game.rated { "Rated" } else { "Casual" }}</Chip>
                <Chip size=ChipSize::Small class="gap-1">
                    <ClockIcon clock=game.clock class="size-3"/>
                    {game.clock}
                </Chip>
            </div>
        </div>
    }
}

#[component]
fn OngoingGameCard(game: OngoingGame) -> impl IntoView {
    let opponent = game.opponent;
    let crop = match game.board {
        0 => "absolute max-w-none w-[123.39%] -left-[7.76%] -top-[1.29%]",
        1 => "absolute max-w-none w-[104.69%] -left-[2.82%] -top-[7.2%]",
        _ => "absolute max-w-none w-[159.02%] -left-[28.02%] -top-[28.02%]",
    };
    let time_left = if game.time_left_seconds >= 3600 {
        let hours = game.time_left_seconds / 3600;
        let minutes = (game.time_left_seconds % 3600) / 60;
        let hour_label = if hours == 1 { "hour" } else { "hours" };
        format!("{hours} {hour_label} {minutes} min")
    } else {
        let minutes = game.time_left_seconds / 60;
        let seconds = game.time_left_seconds % 60;
        format!("{minutes} min {seconds} sec")
    };

    view! {
        <div class="relative aspect-square overflow-hidden rounded-[6px] border border-border bg-[#2b221e] text-foreground">
            <img class=crop src=format!("assets/home/board{}.png", game.board) alt="Game board"/>
            <div class="absolute inset-0 bg-linear-to-b from-black/75 via-transparent to-black/80"></div>
            <div class="absolute inset-x-2 top-2 flex items-center justify-between gap-1">
                <div class="flex min-w-0 items-center gap-1.5">
                    <img class="size-8 shrink-0 rounded-full" src=format!("assets/home/player{}.png", opponent.avatar) alt=""/>
                    <span class="min-w-0 text-[10px] leading-tight"><span class="block truncate font-semibold">{opponent.name}</span>{opponent.rating}</span>
                </div>
                <div class="flex shrink-0 items-center gap-1 text-[10px] font-medium">
                    <Chip size=ChipSize::Small class=if game.my_turn { "gap-1 bg-[#00c853] px-2 text-black" } else { "gap-1 bg-[#a51f35] px-2 text-white" }>
                        <img
                            class="size-3"
                            src=if game.my_turn { "assets/icons/alarm-clock-black.svg" } else { "assets/icons/alarm-clock-white.svg" }
                            alt=""
                        />
                        {time_left}
                    </Chip>
                </div>
            </div>
            <div class="absolute inset-x-2 bottom-2 flex items-center gap-1 text-[10px] font-medium">
                <Chip size=ChipSize::Small>{if game.full_variant { "Full" } else { "Basic" }}</Chip>
                <Chip size=ChipSize::Small>{if game.rated { "Rated" } else { "Casual" }}</Chip>
                <Chip size=ChipSize::Small class="gap-1">
                    <ClockIcon clock=game.time_control class="size-3"/>
                    {game.time_control}
                </Chip>
            </div>
        </div>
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
    let live_game_filters = RwSignal::new(LiveGameFilters::default());
    let live_game_sort = RwSignal::new(LiveGameSort::default());
    let ongoing_game_sort = RwSignal::new(OngoingGameSort::default());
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
    let live_games = Memo::new(move |_| {
        let mut list = GAMES.to_vec();
        let selected = live_game_filters.get();
        list.retain(|game| {
            let game_type = match game.game_type {
                GameType::HumanVsHuman => selected.human_vs_human,
                GameType::HumanVsBot => selected.human_vs_bot,
                GameType::BotVsBot => selected.bot_vs_bot,
            };
            let variant = if game.full_variant { selected.full } else { selected.basic };
            let mode = if game.rated { selected.rated } else { selected.casual };
            let time = match game.clock {
                "1+2" => selected.one_two,
                "3+3" => selected.three_three,
                "5+4" => selected.five_four,
                "10+10" => selected.ten_ten,
                "20+20" => selected.twenty_twenty,
                _ => selected.custom,
            };
            let rating = game.players[0].rating.max(game.players[1].rating);
            let players_rating = if rating < 1000 {
                selected.players_under_1000
            } else if rating < 1500 {
                selected.players_1000_1500
            } else if rating <= 2000 {
                selected.players_1500_2000
            } else {
                selected.players_over_2000
            };
            game_type && variant && mode && time && players_rating
                && (!selected.only_friends || game.friend)
        });

        let sort_state = live_game_sort.get();
        list.sort_by(|left, right| {
            let mut order = Ordering::Equal;
            if sort_state.rated_first {
                order = right.rated.cmp(&left.rated);
            }
            if order == Ordering::Equal && sort_state.full_first {
                order = right.full_variant.cmp(&left.full_variant);
            }
            if order == Ordering::Equal && sort_state.human_vs_human_first {
                let left_human = left.game_type == GameType::HumanVsHuman;
                let right_human = right.game_type == GameType::HumanVsHuman;
                order = right_human.cmp(&left_human);
            }
            if order == Ordering::Equal {
                if let Some(descending) = sort_state.time {
                    order = compare_sort_value(challenge_time_key(left.clock), challenge_time_key(right.clock), descending);
                }
            }
            if order == Ordering::Equal {
                if let Some(descending) = sort_state.players_rating {
                    let left_rating = left.players[0].rating.max(left.players[1].rating);
                    let right_rating = right.players[0].rating.max(right.players[1].rating);
                    order = compare_sort_value(left_rating, right_rating, descending);
                }
            }
            order
        });
        list
    });
    let ongoing_games = Memo::new(move |_| {
        let mut list = ONGOING_GAMES.to_vec();
        let sort_state = ongoing_game_sort.get();
        let summarize = |games: &[OngoingGame]| {
            games
                .iter()
                .map(|game| {
                    format!(
                        "{} (human={}, my_turn={}, time_left={}s)",
                        game.opponent.name,
                        game.against_human,
                        game.my_turn,
                        game.time_left_seconds,
                    )
                })
                .collect::<Vec<_>>()
                .join(" -> ")
        };
        leptos::logging::log!(
            "[ongoing-sort] recompute: against_human_first={}, my_turn_first={}, time_left_first={}",
            sort_state.against_human_first,
            sort_state.my_turn_first,
            sort_state.time_left_first,
        );
        leptos::logging::log!("[ongoing-sort] before: {}", summarize(&list));
        list.sort_by(|left, right| {
            let mut order = Ordering::Equal;
            if sort_state.my_turn_first {
                order = right.my_turn.cmp(&left.my_turn);
            }
            if order == Ordering::Equal && sort_state.time_left_first {
                order = left.time_left_seconds.cmp(&right.time_left_seconds);
            }
            if order == Ordering::Equal && sort_state.against_human_first {
                order = right.against_human.cmp(&left.against_human);
            }
            leptos::logging::log!(
                "[ongoing-sort] compare {} vs {} => {:?}",
                left.opponent.name,
                right.opponent.name,
                order,
            );
            order
        });
        leptos::logging::log!("[ongoing-sort] after: {}", summarize(&list));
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
            <h1 class="mr-auto pl-[3px] text-h3 text-heading">"My Ongoing Games"</h1>
            <OngoingGameSortMenu sort=ongoing_game_sort/>
        </div>
        <Carousel class="-mr-3 md:mr-0">
            <CarouselContent class="ml-0 gap-3">
                {move || ongoing_games.get().into_iter().map(|game| {
                    leptos::logging::log!("[ongoing-sort] render card: {}", game.opponent.name);
                    view! {
                        <CarouselItem class="max-w-[300px] basis-[300px] pl-0">
                            <OngoingGameCard game/>
                        </CarouselItem>
                    }
                }).collect_view()}
            </CarouselContent>
            <CarouselPrevious class="left-2 hidden md:flex disabled:hidden"/>
            <CarouselNext class="right-5 hidden md:flex disabled:hidden"/>
        </Carousel>
    </section>
    <section class="mt-6">
    <div class="mb-3 flex items-center gap-2">
    <h2 class="mr-auto pl-[3px] text-h3 text-heading">"Open Challenges"</h2>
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
    <div class="mb-3 flex items-center gap-2"><h2 class="mr-auto text-h3 text-heading">"Live Games"</h2><LiveGameSortMenu sort=live_game_sort/><LiveGameFilterMenu filters=live_game_filters page/></div>
    <Carousel class="-mr-3 md:mr-0">
    <CarouselContent class="ml-0 gap-3">
    {move||{
    let list=live_games.get();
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
        <p>{format!("{} · {} · {} · Opponent rating {}",item.variant(),item.mode(),item.clock,item.rating_range.map(|(minimum, maximum)| format!("{minimum}–{maximum}")).unwrap_or_else(|| "±500".to_owned()))}</p>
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
