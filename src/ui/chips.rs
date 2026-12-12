use leptos::prelude::*;

#[component]
pub fn ChipItem(#[prop(into)] label: String) -> impl IntoView {
    view! {
        <label data-name="ChipItem" class="inline-flex h-8 cursor-pointer items-center rounded-full bg-muted px-3 text-xs font-medium text-foreground has-checked:bg-primary has-checked:text-primary-foreground has-focus-visible:ring-2 has-focus-visible:ring-ring">
            <input type="checkbox" class="sr-only" />
            <span>{label}</span>
        </label>
    }
}

#[component]
pub fn ChipsContainer(children: Children) -> impl IntoView {
    view! {
        <div data-name="ChipsContainer" class="flex flex-wrap items-center gap-2">
            {children()}
        </div>
    }
}
