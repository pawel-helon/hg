use crate::sample::{Challenge, Player};
use hg::ui::{
    button::{Button, ButtonVariant},
    popover::{Popover, PopoverContent, PopoverDescription, PopoverTrigger},
    sheet::SheetBody,
};
use leptos::prelude::*;
use std::time::Duration;

pub(super) const LOCAL_PLAYER: Player = Player {
    name: "Your Name",
    rating: 2200,
    avatar: 5,
};
const FIELD: &str = "h-9 w-full appearance-none rounded-[6px] border bg-background px-[9px] text-p-base-thick text-foreground";
const ACTION: &str = "h-10 w-full rounded-[6px]";

#[derive(Clone, Copy)]
struct Settings {
    rated: bool,
    range: u16,
}

#[component]
fn GameSettings(saved: RwSignal<Settings>, editing: RwSignal<bool>) -> impl IntoView {
    let draft = RwSignal::new(saved.get_untracked());
    let save = move |_| {
        saved.set(draft.get_untracked());
        editing.set(false);
    };
    view! {
        <div class="grid gap-2 text-p-small-thin text-subtle">
            <label class="relative grid gap-0.5">
                "Variant"
                <select class=FIELD><option>"Full"</option></select>
                <icons::ChevronDown size=16 attr:class="pointer-events-none absolute right-2 bottom-2.5 text-foreground"/>
            </label>
            <label class="relative grid gap-0.5">
                "Mode"
                <select class=FIELD on:change=move |ev| draft.update(|d| d.rated=event_target_value(&ev)=="rated")>
                    <option value="rated" selected=saved.get_untracked().rated>"Rated"</option>
                    <option value="casual" selected=!saved.get_untracked().rated>"Casual"</option>
                </select>
                <icons::ChevronDown size=16 attr:class="pointer-events-none absolute right-2 bottom-2.5 text-foreground"/>
            </label>
            <label class="relative grid gap-0.5">
                "Opponent rating"
                <select class=FIELD on:change=move |ev| {
                    if let Ok(range) = event_target_value(&ev).parse() {
                        draft.update(|d| d.range=range);
                    }
                }>
                    {[100u16, 200, 300, 400, 500].map(|n| view! {
                        <option value=n selected=saved.get_untracked().range==n>{format!("± {n}")}</option>
                    }).collect_view()}
                </select>
                <icons::ChevronDown size=16 attr:class="pointer-events-none absolute right-2 bottom-2.5 text-foreground"/>
            </label>
        </div>
        <div class="mt-2 grid gap-2">
            <Button class="w-full rounded-[6px]" variant=ButtonVariant::Ghost on:click=move |_|editing.set(false)>"Cancel"</Button>
            <Button class=ACTION on:click=save>"Save"</Button>
        </div>
    }
}

#[component]
fn Unavailable(label: &'static str) -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger class="w-full cursor-pointer rounded-[6px]">{label}</PopoverTrigger>
            <PopoverContent><PopoverDescription>"This action has been disabled."</PopoverDescription></PopoverContent>
        </Popover>
    }
}

#[component]
pub(super) fn CreateGame(publish: Callback<Challenge>, existing: Signal<bool>) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let editing = RwSignal::new(false);
    let saved = RwSignal::new(Settings {
        rated: true,
        range: 500,
    });
    let blitz = RwSignal::new(false);
    let toast = RwSignal::new(None::<&'static str>);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let down = RwSignal::new(None::<i32>);
    let dismiss = move || {
        if editing.get_untracked() {
            editing.set(false);
        } else if let Some(node) = dialog.get_untracked() {
            node.close();
        }
    };
    let create = move |_| {
        let settings = saved.get_untracked();
        let message = if existing.get_untracked() {
            "Your challenge has been updated."
        } else {
            "Your game has been created."
        };
        publish.run(Challenge {
            player: LOCAL_PLAYER,
            blitz: blitz.get_untracked(),
            rated: settings.rated,
            rating_range: Some(settings.range),
        });
        dismiss();
        toast.set(Some(message));
        timer.update_value(|handle| {
            if let Some(previous) = handle.take() {
                previous.clear();
            }
            *handle =
                set_timeout_with_handle(move || toast.set(None), Duration::from_millis(1500)).ok();
        });
    };
    view! {
        <div class="pointer-events-none fixed inset-x-0 bottom-[calc(var(--nav-height)+12px)] mx-auto flex max-w-3xl justify-end px-3">
            <Button class="pointer-events-auto h-10 w-[122px] px-2 shadow-lg" on:click=move |_| {
                toast.set(None);
                if let Some(node) = dialog.get_untracked() { let _ = node.show_modal(); }
            }>
                <img class="size-4" src="assets/icons/new-game.svg" alt=""/>"New Game"
            </Button>
        </div>
        <dialog node_ref=dialog aria-labelledby="create-title"
            class="fixed inset-0 m-0 h-dvh max-h-none w-full max-w-none bg-transparent text-foreground backdrop:bg-black/60 backdrop:backdrop-blur-sm open:flex open:items-end"
            on:cancel=move |ev: web_sys::Event| {ev.prevent_default(); dismiss();}>
            <button type="button" class="absolute inset-0" tabindex="-1" aria-label="Dismiss" on:click=move |_|dismiss()></button>
            <section class="relative mx-auto max-h-full w-full max-w-lg overflow-y-auto overscroll-contain rounded-t-[6px] bg-background px-3 pt-6 pb-[max(24px,env(safe-area-inset-bottom))] shadow-[0_-4px_8px_#0004]"
                on:pointerdown=move |ev|down.set(Some(ev.client_y()))
                on:pointerup=move |ev| {
                    if down.get_untracked().is_some_and(|y| ev.client_y()-y>70) { dismiss(); }
                    down.set(None);
                }>
                <header class="mb-6 flex touch-none items-center justify-between text-heading">
                    <h2 id="create-title" class="text-h3">{move || if editing.get() {"Game Settings"} else {"New Game"}}</h2>
                    <button class="grid size-6 cursor-pointer place-items-center" aria-label="Close" on:click=move |_|dismiss()>
                        <icons::X size=16 stroke_width=3/>
                    </button>
                </header>
                <SheetBody>
                    <Show when=move || editing.get() fallback=move || view! {
                        <div class="grid gap-2">
                            <div class="flex gap-2">
                                <label class="relative flex h-10 flex-1 items-center justify-center gap-2 rounded-[6px] border text-p-base-thick hover:bg-muted focus-within:ring-2 focus-within:ring-ring">
                                    <img class="size-5" src=move || if blitz.get() {"assets/icons/blitz.svg"} else {"assets/icons/bullet.svg"} alt=""/>
                                    {move || if blitz.get() {"5 + 4"} else {"1 + 2"}}
                                    <select aria-label="Time control" class="absolute inset-0 size-full cursor-pointer opacity-0"
                                        on:change=move |ev| blitz.set(event_target_value(&ev)=="blitz")>
                                        <option value="bullet" selected=!blitz.get_untracked()>"Bullet · 1 + 2"</option>
                                        <option value="blitz" selected=blitz.get_untracked()>"Blitz · 5 + 4"</option>
                                    </select>
                                </label>
                                <button aria-label="Game settings" class="grid size-10 cursor-pointer place-items-center rounded-[6px] border hover:bg-muted"
                                    on:click=move |_|editing.set(true)>
                                    <icons::Ellipsis attr:class="rotate-90"/>
                                </button>
                            </div>
                            <Button class=ACTION on:click=create>
                                {move || if existing.get() {"Update Challenge"} else {"Create Game"}}
                            </Button>
                        </div>
                        <div class="mt-2 grid gap-2">
                            <Unavailable label="Play Bot"/>
                            <a class="grid h-9 place-items-center rounded-[6px] border text-p-base-thick hover:bg-muted" href="?tab=tournaments" on:click=move |_|dismiss()>"Tournaments"</a>
                            <Unavailable label="Custom Game"/>
                        </div>
                    }>
                        <GameSettings saved editing/>
                    </Show>
                </SheetBody>
            </section>
        </dialog>
        <div role="status" class="pointer-events-none fixed inset-x-8 top-8 z-40 mx-auto max-w-[311px]">
            <Show when=move || toast.get().is_some()>
                <div class="flex items-center gap-2 rounded-[6px] border bg-background p-2 text-p-small-thick shadow-md">
                    <span class="grid size-4 place-items-center rounded-full bg-white text-black"><icons::Check size=12 stroke_width=3/></span>
                    {move || toast.get()}
                </div>
            </Show>
        </div>
    }
}
