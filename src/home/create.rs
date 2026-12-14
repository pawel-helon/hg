use super::clock_icon::ClockIcon;
use crate::sample::{Challenge, Player};
use hg::ui::{
    button::{Button, ButtonVariant},
    dropdown_menu::*,
    popover::{Popover, PopoverContent, PopoverDescription, PopoverTrigger},
    sheet::{SHEET_ACTION, SHEET_CANCEL, SheetBody, SheetHeader, SheetTitle},
    sonner::toast_success,
};
use leptos::prelude::*;

pub(super) const CLOCKS: &[&str] = &["1+2", "3+3", "5+4", "10+10", "20+20"];

pub(super) const LOCAL_PLAYER: Player = Player {
    name: "Your Name",
    rating: 2200,
    avatar: 5,
};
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
fn GameSettings(editing: RwSignal<bool>) -> impl IntoView {
    view! {
        <div class="grid gap-2">
            <SheetDropdown label="Variant" options=&["Full","Basic"] selected=RwSignal::new(0)/>
            <SheetDropdown label="Mode" options=&["Rated","Casual"] selected=RwSignal::new(0)/>
            <SheetDropdown label="Opponent rating" options=&["± 100","± 200","± 300","± 400","± 500"] selected=RwSignal::new(4)/>
        </div>
        <div class="grid gap-2">
            <Button class=SHEET_CANCEL variant=ButtonVariant::Outline on:click=move |_|editing.set(false)>"Cancel"</Button>
            <Unavailable label="Save" primary=true/>
        </div>
    }
}

#[component]
pub(super) fn Unavailable(label: &'static str, #[prop(optional)] primary: bool) -> impl IntoView {
    let class = if primary {
        "h-10 w-full cursor-pointer rounded-[6px] border-0 bg-primary text-primary-foreground shadow-xs hover:bg-primary/90 hover:text-primary-foreground"
    } else {
        "w-full cursor-pointer rounded-[6px]"
    };
    view! {
        <Popover open_on_hover=true>
            <PopoverTrigger class=class>{label}</PopoverTrigger>
            <PopoverContent><PopoverDescription>"This action has been disabled."</PopoverDescription></PopoverContent>
        </Popover>
    }
}

#[component]
pub(super) fn CreateGame(publish: Callback<Challenge>, existing: Signal<bool>) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let editing = RwSignal::new(false);
    let clock = RwSignal::new(0usize);
    let down = RwSignal::new(None::<i32>);
    let dismiss = move || {
        if editing.get_untracked() {
            editing.set(false);
        } else if let Some(node) = dialog.get_untracked() {
            node.close();
        }
    };
    let create = move |_| {
        let message = if existing.get_untracked() {
            "Your challenge has been updated."
        } else {
            "Your game has been created."
        };
        publish.run(Challenge {
            player: LOCAL_PLAYER,
            created_order: 0,
            clock: CLOCKS[clock.get_untracked()],
            full_variant: true,
            rated: true,
            friend: false,
            rating_range: Some(500),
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
                                    on:click=move |_|editing.set(true)>
                                    <icons::Ellipsis attr:class="rotate-90"/>
                                </button>
                            </div>
                            <Button class=SHEET_ACTION on:click=create>
                                {move || if existing.get() {"Update Challenge"} else {"Create Game"}}
                            </Button>
                        </div>
                        <div class="grid gap-2">
                            <Unavailable label="Play Bot"/>
                            <Unavailable label="Tournaments"/>
                            <Unavailable label="Custom Game"/>
                        </div>
                    }>
                        <GameSettings editing/>
                    </Show>
                </SheetBody>
            </section>
        </dialog>
    }
}
