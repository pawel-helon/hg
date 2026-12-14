use leptos::prelude::*;
use leptos_ui::clx;
use tw_merge::*;

use crate::hooks::use_random::use_random_id;

mod components {
    use super::*;
    clx! {PopoverTitle, h3, "text-p-small-thick", "mb-1"}
    clx! {PopoverDescription, p, "text-p-small-thick"}
}

pub use components::*;

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverAlign {
    Start,
    StartOuter,
    End,
    EndOuter,
    #[default]
    Center,
}

#[derive(Clone)]
struct PopoverContext {
    anchor_name: String,
    target_id: String,
    open_on_hover: bool,
}

#[component]
pub fn Popover(
    children: Children,
    #[prop(optional, into)] anchor_name: Option<String>,
    #[prop(default = PopoverAlign::default())] align: PopoverAlign,
    #[prop(default = false)] open_on_hover: bool,
) -> impl IntoView {
    let popover_id = use_random_id();
    let popover_anchor_name = anchor_name.unwrap_or_else(|| format!("--anchor_{}", popover_id));
    let popover_target_id = format!("popover_{}", popover_id);

    let (position_styles, transform_origin) = match align {
        PopoverAlign::Start => (
            "left: anchor(left);
                bottom: anchor(top);
                margin-bottom: 8px;
                @position-try(flip-block) {
                top: anchor(bottom);
                bottom: auto;
                margin-top: 8px;
                margin-bottom: 0;
                }"
            .to_string(),
            "left top".to_string(),
        ),
        PopoverAlign::StartOuter => (
            "right: anchor(left);
                top: anchor(top);
                margin-right: 8px;
                @position-try(flip-block) {
                top: anchor(bottom);
                margin-top: 8px;
                }"
            .to_string(),
            "right top".to_string(),
        ),
        PopoverAlign::End => (
            "right: anchor(right);
                bottom: anchor(top);
                margin-bottom: 8px;
                @position-try(flip-block) {
                top: anchor(bottom);
                bottom: auto;
                margin-top: 8px;
                margin-bottom: 0;
                }"
            .to_string(),
            "right top".to_string(),
        ),
        PopoverAlign::EndOuter => (
            "left: anchor(right);
                top: anchor(top);
                margin-left: 8px;
                @position-try(flip-block) {
                top: anchor(bottom);
                margin-top: 8px;
                }"
            .to_string(),
            "left top".to_string(),
        ),
        PopoverAlign::Center => (
            "position-area: block-start;".to_string(),
            "center top".to_string(),
        ),
    };

    let ctx = PopoverContext {
        anchor_name: popover_anchor_name.clone(),
        target_id: popover_target_id.clone(),
        open_on_hover,
    };

    view! {
        <leptos::context::Provider value=ctx>
            <style>
                {format!(
                    "
                #{popover_target_id} {{
                position-anchor: {popover_anchor_name};
                inset: auto;
                {position_styles}
                position-try-fallbacks: flip-block;
                position-try-order: most-height;
                position-visibility: anchors-visible;
                
                /* Open State */
                &:popover-open {{
                opacity: 1;
                transform: scale(1) translateY(0px);
                
                @starting-style {{
                opacity: 0;
                transform: scale(0.95) translateY(-2px);
                }}
                }}
                
                /* Closed State */
                & {{
                transition: 
                display 0.2s allow-discrete,
                overlay 0.2s allow-discrete,
                transform 0.15s cubic-bezier(0.16, 1, 0.3, 1),
                opacity 0.15s ease-out;
                opacity: 0;
                transform: scale(0.95) translateY(-2px);
                transform-origin: var(--popover-transform-origin, {transform_origin});
                }}
                }}
                ",
                )}
            </style>

            <div>{children()}</div>
        </leptos::context::Provider>
    }
}

#[component]
pub fn PopoverTrigger(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<PopoverContext>();
    let target_id = ctx.target_id.clone();
    let popover_target = (!ctx.open_on_hover).then(|| ctx.target_id.clone());
    let button_class = tw_merge!(
        "px-4 py-2 h-9 inline-flex justify-center items-center text-sm font-medium whitespace-nowrap rounded-md transition-colors w-fit cursor-pointer hover:cursor-pointer focus-visible:outline-hidden focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 [&_svg:not(:last-child)]:mr-2 [&_svg:not(:first-child)]:ml-2 border bg-background border-input hover:bg-accent hover:text-accent-foreground",
        class
    );

    view! {
        <button
            class=button_class
            style=format!("anchor-name: {}", ctx.anchor_name)
            popovertarget=popover_target
            data-popover-trigger=ctx.open_on_hover.then_some(target_id)
            tabindex="0"
            type="button"
        >
            {children()}
        </button>
    }
}

#[component]
pub fn PopoverContent(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = true)] show_close_button: bool,
) -> impl IntoView {
    let ctx = expect_context::<PopoverContext>();
    let class = tw_merge!(
        "fixed z-50 my-2 w-[212px] max-w-[calc(100vw-1rem)] overflow-auto rounded-[6px] border border-border bg-popover p-2 text-popover-foreground shadow-[0_4px_2px_rgb(0_0_0/0.25)]",
        class
    );

    let target_id = ctx.target_id.clone();

    view! {
        <div class=class id=target_id.clone() popover="auto">
            <div class="text-left text-p-small-thick">
                <div class="wrap-anywhere">{children()}</div>
                {show_close_button.then(|| view! {
                    <button
                        type="button"
                        aria-label="Close popover"
                        popovertarget=ctx.target_id
                        popovertargetaction="hide"
                        class="relative grid size-4 shrink-0 cursor-pointer place-items-center rounded-sm before:absolute before:-inset-1 focus-visible:ring-2 focus-visible:ring-ring"
                    >
                        <icons::X size=16 stroke_width=2 attr:aria-hidden="true"/>
                    </button>
                })}
            </div>
        </div>

        <script>
            {format!(
                r#"
                (() => {{
                    const p = document.getElementById('{target_id}');
                    if (!p || p.dataset.init) return;
                    p.dataset.init = '1';
                    p.addEventListener('click', e => e.target.closest('[data-name="CommandItem"]') && p.hidePopover());
                    const trigger = document.querySelector('[data-popover-trigger="{target_id}"]');
                    if (!trigger) return;

                    const desktopHover = window.matchMedia('(hover: hover) and (pointer: fine)');
                    let closeTimer;
                    let lastPointerType = '';
                    const open = () => {{
                        clearTimeout(closeTimer);
                        if (!p.matches(':popover-open')) p.showPopover();
                    }};
                    const closeSoon = () => {{
                        clearTimeout(closeTimer);
                        closeTimer = setTimeout(() => {{
                            if (!trigger.matches(':hover') && !p.matches(':hover')) p.hidePopover();
                        }}, 120);
                    }};

                    trigger.addEventListener('pointerenter', event => {{
                        lastPointerType = event.pointerType;
                        if (desktopHover.matches && event.pointerType !== 'touch') open();
                    }});
                    trigger.addEventListener('pointerleave', event => {{
                        if (desktopHover.matches && event.pointerType !== 'touch') closeSoon();
                    }});
                    p.addEventListener('pointerenter', event => {{
                        if (desktopHover.matches && event.pointerType !== 'touch') clearTimeout(closeTimer);
                    }});
                    p.addEventListener('pointerleave', event => {{
                        if (desktopHover.matches && event.pointerType !== 'touch') closeSoon();
                    }});
                    trigger.addEventListener('pointerdown', event => {{
                        lastPointerType = event.pointerType;
                    }});
                    trigger.addEventListener('click', event => {{
                        if (!desktopHover.matches || event.detail === 0 || lastPointerType === 'touch') p.togglePopover();
                    }});
                }})();
                "#,
            )}
        </script>
    }
}
