use leptos::prelude::*;

#[component]
pub(crate) fn ClockIcon(clock: &'static str, class: &'static str) -> impl IntoView {
    match clock {
        "1+2" => view! {<img class=class alt="" src="assets/icons/game_time/bullet_16x16.svg"/>}.into_any(),
        "3+3" | "5+4" => view! {<img class=class alt="" src="assets/icons/game_time/blizzard_16x16.svg"/>}.into_any(),
        "10+10" => view! {<img class=class alt="" src="assets/icons/game_time/rabbit_16x16.svg"/>}.into_any(),
        "20+20" => view! {<img class=class alt="" src="assets/icons/game_time/turtle_16x16.svg"/>}.into_any(),
        "Correspondence" => view! {<img class=class alt="" src="assets/icons/game_time/correspondence_16x16.svg"/>}.into_any(),
        _ => view! {
            <svg class=class viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                <circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>
            </svg>
        }.into_any(),
    }
}

#[component]
pub(crate) fn BlackClockIcon(clock: &'static str, class: &'static str) -> impl IntoView {
    match clock {
        "1+2" => view! {<img class=class alt="" src="assets/icons/game_time/bullet_black_16x16.svg"/>}.into_any(),
        "3+3" | "5+4" => view! {<img class=class alt="" src="assets/icons/game_time/blizzard_black_16x16.svg"/>}.into_any(),
        "10+10" => view! {<img class=class alt="" src="assets/icons/game_time/rabbit_black_16x16.svg"/>}.into_any(),
        "20+20" => view! {<img class=class alt="" src="assets/icons/game_time/turtle_black_16x16.svg"/>}.into_any(),
        "Correspondence" => view! {<img class=class alt="" src="assets/icons/game_time/correspondence_black_16x16.svg"/>}.into_any(),
        _ => view! {
            <svg class=class viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                <circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>
            </svg>
        }.into_any(),
    }
}
