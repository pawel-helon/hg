use leptos::prelude::*;
use leptos::context::Provider;
use tw_merge::*;

#[derive(Clone)]
struct HoverCardContext {
    content_id: String,
}

/// A floating card that appears while its trigger is hovered or focused.
#[component]
pub fn HoverCard(
    children: Children,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let content_id = crate::hooks::use_random::use_random_id_for("hover-card");
    let ctx = HoverCardContext { content_id };

    view! {
        <Provider value=ctx>
            <div class=tw_merge!("group/hover-card relative inline-flex", class) data-name="HoverCard">
                {children()}
            </div>
        </Provider>
    }
}

#[component]
pub fn HoverCardTrigger(
    children: Children,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<HoverCardContext>();

    view! {
        <span
            class=tw_merge!("inline-flex", class)
            tabindex="0"
            aria-describedby=ctx.content_id
            data-name="HoverCardTrigger"
        >
            {children()}
        </span>
    }
}

#[component]
pub fn HoverCardContent(
    children: Children,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<HoverCardContext>();

    view! {
        <div
            id=ctx.content_id
            role="tooltip"
            data-name="HoverCardContent"
            class=tw_merge!(
                "invisible pointer-events-none absolute left-1/2 top-full z-50 w-72 -translate-x-1/2 rounded-md border border-border bg-popover p-4 text-popover-foreground opacity-0 shadow-md transition-all duration-150 group-hover/hover-card:visible group-hover/hover-card:pointer-events-auto group-hover/hover-card:opacity-100 group-focus-within/hover-card:visible group-focus-within/hover-card:pointer-events-auto group-focus-within/hover-card:opacity-100",
                class
            )
        >
            {children()}
        </div>
    }
}
