use crate::sample::*;
use hg::ui::{
    button::{Button, ButtonVariant},
    carousel::*,
    pagination::PaginationNav,
    popover::{Popover, PopoverAlign, PopoverContent, PopoverDescription, PopoverTrigger},
    sheet::{SheetBody, SheetTitle},
};
use leptos::prelude::*;

const CONTROL: &str = "grid size-8 cursor-pointer place-items-center rounded-lg border hover:bg-muted disabled:cursor-default disabled:opacity-40";
const ROW: &str = "flex w-full cursor-pointer items-center justify-between rounded-md border p-3 text-left hover:bg-muted";
const CHIP: &str =
    "inline-flex h-8 items-center gap-1.5 rounded-full bg-muted px-2.5 max-[360px]:px-1.5";
#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Filter,
    New,
    Challenge(Challenge),
    Game(Game),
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

const SORT_FILTER_ENABLED: bool = false;

#[component]
fn ListControl(label: &'static str, children: Children, on_press: Callback<()>) -> impl IntoView {
    if SORT_FILTER_ENABLED {
        return view! {
            <button class=CONTROL aria-label=label on:click=move |_| on_press.run(())>
                {children()}
            </button>
        }
        .into_any();
    }
    view! {
        <Popover align=PopoverAlign::End>
            <PopoverTrigger class="h-8 w-8 cursor-pointer rounded-lg p-0 hover:bg-muted" attr:aria-label=label>
                {children()}
            </PopoverTrigger>
            <PopoverContent>
                <PopoverDescription>"This action has been disabled."</PopoverDescription>
            </PopoverContent>
        </Popover>
    }.into_any()
}

#[component]
fn Sort(descending: RwSignal<Option<bool>>, label: &'static str) -> impl IntoView {
    let cycle = Callback::new(move |()| {
        descending.update(|v| {
            *v = match v {
                None => Some(true),
                Some(true) => Some(false),
                Some(false) => None,
            }
        })
    });
    view! {
    <ListControl label on_press=cycle>
    <svg class="size-4" class:rotate-180=move||descending.get()==Some(false) viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><path d="M5 14V2L2 5M5 2l3 3m3-3v12l-3-3m3 3 3-3"/></svg>
    </ListControl>}
}

#[component]
fn ChallengeRow(item: Challenge, overlay: Overlay) -> impl IntoView {
    let p = item.player;
    view! {
    <button class="flex w-full cursor-pointer items-center gap-2 rounded-[6px] border p-2 text-left text-p-small-thick hover:bg-background-hover hover:border-subtle max-[360px]:gap-1" on:click=move |_|overlay.open(Panel::Challenge(item))>
    <img class="size-10 rounded-full" src=format!("assets/home/player{}.png",p.avatar) alt=""/>
    <span class="mr-auto min-w-0"><span class="block truncate">{p.name}</span>{p.rating}</span>
    <span class=CHIP>"Full"</span><span class=CHIP>{item.mode()}</span>
    <span class=CHIP><img class="size-3" alt=if item.blitz{"Blitz"}else{"Bullet"} src=if item.blitz{"assets/icons/blitz.svg"}else{"assets/icons/bullet.svg"}/>{item.clock()}</span>
    </button>}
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
    let overlay = Overlay {
        node: NodeRef::new(),
        panel: RwSignal::new(Panel::New),
    };
    let items = RwSignal::new(challenges());
    let games = RwSignal::new(GAMES.to_vec());
    let filter = RwSignal::new(None::<bool>);
    let sort = RwSignal::new(None::<bool>);
    let game_sort = RwSignal::new(None::<bool>);
    let page = RwSignal::new(0usize);
    let rows = Memo::new(move |_| {
        let mut list = items.get();
        let speed = filter.get();
        list.retain(|c| speed.is_none_or(|b| b == c.blitz));
        if let Some(desc) = sort.get() {
            list.sort_by_key(|c| c.player.rating);
            if desc {
                list.reverse();
            }
        }
        list
    });
    let last = move || rows.get().len().saturating_sub(1) / 5;
    let current = move || page.get().min(last());
    let draft = RwSignal::new(true);
    let rated = RwSignal::new(true);
    let dialog = overlay.node;
    view! {
    <main class="mx-auto max-w-3xl px-3 pb-16">
    <header class="flex h-[60px] items-center">
    <Popover align=PopoverAlign::Start>
        <PopoverTrigger class="w-9 cursor-pointer rounded-[10px] p-0 hover:bg-muted" attr:aria-label="Menu">
            <svg class="size-4" viewBox="0 0 16 16" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"><path d="M3 3h10M3 8h10M3 13h10"/></svg>
        </PopoverTrigger>
        <PopoverContent>
            <PopoverDescription>"This action has been disabled."</PopoverDescription>
        </PopoverContent>
    </Popover>
    </header>
    <section class="mt-3">
    <div class="mb-3 flex items-center gap-2">
    <h1 class="mr-auto pl-[3px] text-h3 text-heading">"Open Challenges"</h1>
    <Sort descending=sort label="Sort challenges by rating"/>
    <ListControl label="Filter challenges" on_press=Callback::new(move |()| overlay.open(Panel::Filter))>
    <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"><path d="M1.5 2h13v1L9 9v5l-2-1V9L1.5 3Z"/></svg>
    </ListControl>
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
    let mut list=games.get();
    if let Some(desc)=game_sort.get(){list.sort_by_key(|g|g.players[0].rating.max(g.players[1].rating));if desc{list.reverse();}}
    list.into_iter().map(|game|view!{
    <CarouselItem class="max-w-[220px] basis-[220px] pl-0"><button class="block w-full cursor-pointer text-left" on:click=move |_|overlay.open(Panel::Game(game))><Board game/></button></CarouselItem>
    }).collect_view()
    }}
    </CarouselContent>
    <CarouselPrevious class="left-2 hidden md:flex disabled:hidden"/><CarouselNext class="right-5 hidden md:flex disabled:hidden"/>
    </Carousel>
    </section>
    <div class="pointer-events-none fixed inset-x-0 bottom-[calc(var(--nav-height)+12px)] mx-auto flex max-w-3xl justify-end px-3">
    <Button class="pointer-events-auto h-10 w-[122px] px-2 shadow-lg" on:click=move |_|overlay.open(Panel::New)><img class="size-4" src="assets/icons/new-game.svg" alt=""/>"New Game"</Button>
    </div>
    </main>
    <dialog node_ref=dialog aria-labelledby="sheet-title" class="fixed inset-x-0 top-auto bottom-0 m-0 mx-auto max-h-[90dvh] w-full max-w-lg rounded-t-2xl border bg-background p-4 pb-8 text-foreground backdrop:bg-black/70 backdrop:backdrop-blur-sm">
    <div class="mb-5 flex items-center justify-between">
    <SheetTitle class="text-h3" attr:id="sheet-title">{move||match overlay.panel.get(){Panel::Filter=>"Time control",Panel::New=>"New Game",Panel::Challenge(_)=>"Challenge",Panel::Game(_)=>"Game preview"}}</SheetTitle>
    <button class=CONTROL aria-label="Close" on:click=move |_|overlay.close()><icons::X size=16/></button>
    </div>
    <SheetBody>
    {move||match overlay.panel.get(){
    Panel::Filter=>[("All",None),("Blitz · 5+4",Some(true)),("Bullet · 1+2",Some(false))].into_iter().map(|(label,value)|view!{
    <button class=ROW class:bg-muted=move||filter.get()==value on:click=move |_|{filter.set(value);page.set(0);overlay.close();}>{label}</button>}).collect_view().into_any(),
    Panel::Challenge(item)=>view!{
    <p>{format!("Accept the challenge from {}?",item.player.name)}</p>
    <div class="flex items-center gap-3">
        <img class="size-10 rounded-full" alt="" src=format!("assets/home/player{}.png",item.player.avatar)/>
        <p class="text-p-small-thick">{format!("{} · Full · {} · {}",item.player.rating,item.mode(),item.clock())}</p>
    </div>
    <div class="grid grid-cols-2 gap-3">
    <Button variant=ButtonVariant::Outline class="w-full" on:click=move |_|overlay.close()>"Cancel"</Button>
    <Button class="w-full" on:click=move |_|{
    items.update(|list|list.retain(|c|*c!=item));
    let game=Game{players:[item.player,Player{name:"You",rating:1500,avatar:0}],board:item.player.avatar%3,blitz:item.blitz,rated:item.rated};
    games.update(|list|list.insert(0,game));game_sort.set(None);overlay.open(Panel::Game(game));
    }>"Accept"</Button>
    </div>}.into_any(),
    Panel::Game(game)=>view!{<Board game/><p class="text-p-small-thin text-muted-foreground">{format!("{} · {} · Sample position",if game.rated{"Rated"}else{"Casual"},if game.blitz{"5+4"}else{"1+2"})}</p>}.into_any(),
    Panel::New=>view!{
    <label class="flex justify-between">"Time control"<select class="rounded-md bg-muted px-3 py-1" on:change=move|ev|draft.set(event_target_value(&ev)=="blitz")><option value="blitz" selected=draft.get()>"Blitz · 5+4"</option><option value="bullet" selected=!draft.get()>"Bullet · 1+2"</option></select></label>
    <label class="flex justify-between">"Rated"<input type="checkbox" class="size-5 accent-primary" prop:checked=rated.get() on:change=move|ev|rated.set(event_target_checked(&ev))/></label>
    <Button class="w-full" on:click=move |_|{
    let game=Game{players:[Player{name:"You",rating:1500,avatar:0},PLAYERS[7]],board:if draft.get(){0}else{1},blitz:draft.get(),rated:rated.get()};
    games.update(|list|list.insert(0,game));game_sort.set(None);overlay.open(Panel::Game(game));
    }>"Start demo game"</Button>
    }.into_any()
    }}
    </SheetBody>
    </dialog>
    }
}
