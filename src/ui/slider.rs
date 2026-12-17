use leptos::prelude::*;

fn percent(value: u16, min: u16, max: u16) -> f64 {
    f64::from(value.saturating_sub(min)) / f64::from(max - min) * 100.0
}

#[component]
pub fn Slider(
    value: Signal<(u16, u16)>,
    on_change: Callback<(u16, u16)>,
    min: u16,
    max: u16,
    step: u16,
    #[prop(optional)] reference_value: Option<u16>,
    #[prop(into)] aria_label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let lower_label = format!("{aria_label} minimum");
    let upper_label = format!("{aria_label} maximum");

    view! {
        <div data-name="Slider" class=move || format!("ui-range-slider {class}")>
            <div class="ui-range-slider-track"></div>
            <div
                class="ui-range-slider-fill"
                style=move || {
                    let (lower, upper) = value.get();
                    let left = percent(lower, min, max);
                    let right = percent(upper, min, max);
                    format!("left: {left}%; width: {}%;", right - left)
                }
            ></div>
            {reference_value.filter(|rating| (*rating >= min) && (*rating <= max)).map(|rating| view! {
                <span
                    class="ui-range-slider-indicator"
                    style=move || format!("left: {}%;", percent(rating, min, max))
                    aria-hidden="true"
                ></span>
                <span
                    class="ui-range-slider-indicator-label"
                    style=move || format!("left: {}%;", percent(rating, min, max))
                >
                    {rating}
                </span>
            })}
            <input
                class="ui-range-slider-input ui-range-slider-lower"
                type="range"
                min=min
                max=max
                step=step
                prop:value=move || value.get().0.to_string()
                aria-label=lower_label
                aria-valuetext=move || format!("{} rating", value.get().0)
                on:input=move |ev| {
                    if let Ok(next_lower) = event_target_value(&ev).parse::<u16>() {
                        let (_, current_upper) = value.get_untracked();
                        let upper_limit = current_upper.saturating_sub(step).max(min);
                        on_change.run((next_lower.clamp(min, upper_limit), current_upper));
                    }
                }
            />
            <input
                class="ui-range-slider-input ui-range-slider-upper"
                type="range"
                min=min
                max=max
                step=step
                prop:value=move || value.get().1.to_string()
                aria-label=upper_label
                aria-valuetext=move || format!("{} rating", value.get().1)
                on:input=move |ev| {
                    if let Ok(next_upper) = event_target_value(&ev).parse::<u16>() {
                        let (current_lower, _) = value.get_untracked();
                        let lower_limit = current_lower.saturating_add(step).min(max);
                        on_change.run((current_lower, next_upper.clamp(lower_limit, max)));
                    }
                }
            />
            <span
                class="ui-range-slider-value"
                style=move || format!("left: {}%;", percent(value.get().0, min, max))
            >
                {move || value.get().0}
            </span>
            <span
                class="ui-range-slider-value"
                style=move || format!("left: {}%;", percent(value.get().1, min, max))
            >
                {move || value.get().1}
            </span>
        </div>
    }
}
