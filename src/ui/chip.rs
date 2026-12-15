use leptos::prelude::*;
use tw_merge::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ChipSize {
    Small,
    #[default]
    Medium,
    Large,
}

#[component]
pub fn Chip(
    children: Children,
    #[prop(default = ChipSize::default())] size: ChipSize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let size_class = match size {
        ChipSize::Small => "h-6 px-2 text-[10px]",
        ChipSize::Medium => "h-8 px-3 text-xs",
        ChipSize::Large => "h-9 px-3.5 text-sm",
    };
    let class = tw_merge!(
        "inline-flex shrink-0 items-center justify-center whitespace-nowrap rounded-full bg-muted font-medium text-foreground",
        size_class,
        class
    );

    view! { <span data-name="Chip" class=class>{children()}</span> }
}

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
