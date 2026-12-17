use super::clock_icon::ClockIcon;
use crate::sample::{Challenge, Player};
use hg::ui::{
    button::{Button, ButtonVariant},
    dropdown_menu::*,
    popover::{Popover, PopoverContent, PopoverDescription, PopoverTrigger},
    sheet::{SHEET_ACTION, SHEET_CANCEL, SheetBody, SheetHeader, SheetTitle},
    slider::Slider,
    sonner::toast_success,
    switch::Switch,
};
use leptos::prelude::*;

pub(super) const CLOCKS: &[&str] = &["1+2", "3+3", "5+4", "10+10", "20+20"];

pub(super) const LOCAL_PLAYER: Player = Player {
    name: "Your Name",
    rating: 2200,
    avatar: 5,
};

const OPPONENT_RATING_MIN: u16 = 800;
const OPPONENT_RATING_MAX: u16 = 2600;
const OPPONENT_RATING_STEP: u16 = 50;

#[derive(Clone, Copy, PartialEq)]
struct GameSettingsState {
    full_variant: bool,
    rated: bool,
    opponent_rating: (u16, u16),
}

impl Default for GameSettingsState {
    fn default() -> Self {
        let current_rating = LOCAL_PLAYER.rating;
        Self {
            full_variant: true,
            rated: true,
            opponent_rating: (
                current_rating.saturating_sub(200),
                current_rating.saturating_add(200),
            ),
        }
    }
}
#[component]
fn SheetDropdown(
    label: &'static str,
    options: &'static [&'static str],
    selected: RwSignal<usize>,
    #[prop(optional)] clock: bool,
) -> impl IntoView {
    view! {
        <div class="grid flex-1 gap-0.5 text-p-small-thin text-subtle">
            <span class:sr-only=clock>{label}</span>
            <DropdownMenu native=true>
                <DropdownMenuTrigger class="w-full gap-2 rounded-[6px] px-[9px] text-p-base-thick text-foreground" attr:aria-label=label>
                    {if clock {
                        view! {
                            {move || view! { <ClockIcon clock=options[selected.get()] class="size-5"/> }}
                            {move || options[selected.get()].replace('+', " + ")}
                        }.into_any()
                    } else {
                        view! {
                            <span class="mr-auto">{move || options[selected.get()]}</span>
                            <icons::ChevronDown size=16/>
                        }.into_any()
                    }}
                </DropdownMenuTrigger>
                <DropdownMenuContent class="bg-background text-foreground">
                    <DropdownMenuRadioGroup value=selected>
                        {options.iter().enumerate().map(|(i,option)| view! {
                            <DropdownMenuRadioItem value=i>
                                {if clock {
                                    match *option {
                                        "1+2" => "Bullet · 1 + 2",
                                        "3+3" => "Blitz · 3 + 3",
                                        "5+4" => "Blitz · 5 + 4",
                                        _ => *option,
                                    }
                                } else { *option }}
                            </DropdownMenuRadioItem>
                        }).collect_view()}
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

#[component]
fn GameSettings(
    editing: RwSignal<bool>,
    settings: RwSignal<GameSettingsState>,
    draft: RwSignal<GameSettingsState>,
) -> impl IntoView {
    let cancel = move |_| {
        draft.set(settings.get_untracked());
        editing.set(false);
    };
    let save = move |_| {
        settings.set(draft.get_untracked());
        editing.set(false);
    };
    let opponent_rating = Signal::derive(move || draft.get().opponent_rating);
    let update_opponent_rating = Callback::new(move |range| {
        draft.update(|state| state.opponent_rating = range);
    });
    let full_variant = Signal::derive(move || draft.get().full_variant);
    let update_full_variant = Callback::new(move |checked| {
        draft.update(|state| state.full_variant = checked);
    });
    let rated = Signal::derive(move || draft.get().rated);
    let update_rated = Callback::new(move |checked| {
        draft.update(|state| state.rated = checked);
    });

    view! {
        <div class="grid gap-5">
            <div class="grid gap-2">
                <h3 class="text-p-base-thick">"Opponent Rating"</h3>
                <Slider
                    value=opponent_rating
                    on_change=update_opponent_rating
                    min=OPPONENT_RATING_MIN
                    max=OPPONENT_RATING_MAX
                    step=OPPONENT_RATING_STEP
                    reference_value=LOCAL_PLAYER.rating
                    aria_label="Opponent rating"
                />
            </div>
            <div class="flex items-start justify-between gap-3">
                <div class="min-w-0">
                    <h3 class="text-p-base-thick">"Variant"</h3>
                    <p class="mt-1 text-[10px] leading-[1.4] text-subtle">"Choose between full and basic. Basic is a game without Mosquito, Lady Bug and the Pill Bug."</p>
                </div>
                <div class="flex shrink-0 items-center gap-2">
                    <span class="text-p-base-thick">{move || if full_variant.get() { "Full" } else { "Basic" }}</span>
                    <Switch checked=full_variant on_change=update_full_variant aria_label="Full variant"/>
                </div>
            </div>
            <div class="flex items-start justify-between gap-3">
                <div class="min-w-0">
                    <h3 class="text-p-base-thick">"Mode"</h3>
                    <p class="mt-1 text-[10px] leading-[1.4] text-subtle">"Choose between rated and casual game. Casual game won’t affect your rating."</p>
                </div>
                <div class="flex shrink-0 items-center gap-2">
                    <span class="text-p-base-thick">{move || if rated.get() { "Rated" } else { "Casual" }}</span>
                    <Switch checked=rated on_change=update_rated aria_label="Rated mode"/>
                </div>
            </div>
        </div>
        <div class="grid gap-2">
            <Button class=SHEET_CANCEL variant=ButtonVariant::Outline on:click=cancel>"Cancel"</Button>
            <Button class=SHEET_ACTION on:click=save>"Save"</Button>
        </div>
    }
}

#[component]
pub(super) fn Unavailable(
    label: &'static str,
    #[prop(optional)] primary: bool,
    #[prop(optional)] icon: Option<&'static str>,
) -> impl IntoView {
    let class = if primary {
        "h-10 w-full cursor-pointer rounded-[6px] border-0 bg-primary text-primary-foreground shadow-xs hover:bg-primary/90 hover:text-primary-foreground"
    } else {
        "h-9 w-full cursor-pointer rounded-[6px]"
    };
    view! {
        <Popover open_on_hover=true>
            <PopoverTrigger class=class>
                <span class="inline-flex items-center justify-center gap-2">
                    {icon.map(|src| view! { <img src=src alt="" class="size-4"/> })}
                    {label}
                </span>
            </PopoverTrigger>
            <PopoverContent><PopoverDescription>"This action has been disabled."</PopoverDescription></PopoverContent>
        </Popover>
    }
}

#[component]
pub(super) fn CreateGame(publish: Callback<Challenge>, existing: Signal<bool>) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let editing = RwSignal::new(false);
    let clock = RwSignal::new(0usize);
    let settings = RwSignal::new(GameSettingsState::default());
    let settings_draft = RwSignal::new(GameSettingsState::default());
    let down = RwSignal::new(None::<i32>);
    let dismiss = move || {
        if editing.get_untracked() {
            editing.set(false);
        } else if let Some(node) = dialog.get_untracked() {
            node.close();
        }
    };
    let create = move |_| {
        let game_settings = settings.get_untracked();
        let message = if existing.get_untracked() {
            "Your challenge has been updated."
        } else {
            "Your game has been created."
        };
        publish.run(Challenge {
            player: LOCAL_PLAYER,
            created_order: 0,
            clock: CLOCKS[clock.get_untracked()],
            full_variant: game_settings.full_variant,
            rated: game_settings.rated,
            friend: false,
            rating_range: Some(game_settings.opponent_rating),
        });
        dismiss();
        toast_success(message);
    };
    view! {
        <div class="pointer-events-none fixed inset-x-0 bottom-[calc(var(--nav-height)+12px)] mx-auto flex max-w-3xl justify-end px-3">
            <Button class="pointer-events-auto h-10 w-[122px] px-2 shadow-lg" on:click=move |_| {
                if let Some(node) = dialog.get_untracked() { let _ = node.show_modal(); }
            }>
                <img class="size-4" src="assets/icons/new-game.svg" alt=""/>"New Game"
            </Button>
        </div>
        <dialog node_ref=dialog aria-labelledby="create-title"
            class="fixed inset-0 m-0 h-dvh max-h-none w-full max-w-none bg-transparent text-foreground backdrop:bg-black/60 backdrop:backdrop-blur-sm open:flex open:items-end"
            on:cancel=move |ev: web_sys::Event| {ev.prevent_default(); dismiss();}>
            <button type="button" class="absolute inset-0" tabindex="-1" aria-label="Dismiss" on:click=move |_|dismiss()></button>
            <section class="bottom-sheet relative max-h-full" data-settings=move || editing.get().to_string()
                on:pointerdown=move |ev|down.set(Some(ev.client_y()))
                on:pointerup=move |ev| {
                    if down.get_untracked().is_some_and(|y| ev.client_y()-y>70) { dismiss(); }
                    down.set(None);
                }>
                <SheetHeader class="touch-none">
                    <SheetTitle attr:id="create-title">{move || if editing.get() {"Game Settings"} else {"New game"}}</SheetTitle>
                    <button class="sheet-dismiss" aria-label="Close" on:click=move |_|dismiss()>
                        <icons::X size=16/>
                    </button>
                </SheetHeader>
                <SheetBody>
                    <Show when=move || editing.get() fallback=move || view! {
                        <div class="grid gap-2">
                            <div class="flex gap-2">
                                <SheetDropdown label="Time control" options=CLOCKS selected=clock clock=true/>
                                <button aria-label="Game settings" class="grid h-9 w-10 cursor-pointer place-items-center rounded-[6px] border hover:bg-muted"
                                    on:click=move |_| {
                                        settings_draft.set(settings.get_untracked());
                                        editing.set(true);
                                    }>
                                    <icons::Ellipsis attr:class="rotate-90"/>
                                </button>
                            </div>
                            <Button class=SHEET_ACTION on:click=create>
                                {move || if existing.get() {"Update Challenge"} else {"Create Game"}}
                            </Button>
                        </div>
                        <div class="grid gap-2">
                            <Unavailable label="Play Bot" icon="assets/icons/cpu_16x16.svg"/>
                            <Unavailable label="Play a friend" icon="assets/icons/friend_16x16.svg"/>
                            <Unavailable label="Tournaments" icon="assets/icons/trophy_16x16.svg"/>
                            <Unavailable label="Custom Game" icon="assets/icons/custom_16x16.svg"/>
                        </div>
                    }>
                        <GameSettings editing settings draft=settings_draft/>
                    </Show>
                </SheetBody>
            </section>
        </dialog>
    }
}
