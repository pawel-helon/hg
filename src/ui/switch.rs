use leptos::prelude::*;

#[component]
pub fn Switch(
    checked: Signal<bool>,
    on_change: Callback<bool>,
    #[prop(into)] aria_label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <button
            data-name="Switch"
            data-state=move || if checked.get() { "checked" } else { "unchecked" }
            type="button"
            role="switch"
            aria-label=aria_label
            aria-checked=move || checked.get().to_string()
            class=move || format!("ui-switch {class}")
            on:click=move |_| on_change.run(!checked.get_untracked())
        >
            <span
                data-state=move || if checked.get() { "checked" } else { "unchecked" }
                class=move || if checked.get() { "ui-switch-thumb ui-switch-thumb-on" } else { "ui-switch-thumb" }
            ></span>
        </button>
    }
}
