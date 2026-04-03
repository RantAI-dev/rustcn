use leptix_tooltip::{
    Tooltip as LeptixTooltip, TooltipContent as LeptixTooltipContent,
    TooltipPortal as LeptixTooltipPortal, TooltipProvider as LeptixTooltipProvider,
    TooltipTrigger as LeptixTooltipTrigger,
};
use leptos::{prelude::*, web_sys};
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn TooltipProvider(
    #[prop(into, optional, default = 0.into())] delay_duration: MaybeProp<i32>,
    #[prop(into, optional, default = 300.into())] skip_delay_duration: MaybeProp<i32>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixTooltipProvider
            delay_duration=delay_duration
            skip_delay_duration=skip_delay_duration
        >
            {children.with_value(|children| children())}
        </LeptixTooltipProvider>
    }
}

#[component]
pub fn Tooltip(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] delay_duration: MaybeProp<i32>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixTooltip
            open=open
            default_open=default_open
            on_open_change=on_open_change
            delay_duration=delay_duration
        >
            {children.with_value(|children| children())}
        </LeptixTooltip>
    }
}

#[component]
pub fn TooltipTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixTooltipTrigger
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="tooltip-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixTooltipTrigger>
    }
}

#[component]
pub fn TooltipContent(
    #[prop(into, optional)] side: MaybeProp<String>,
    #[prop(into, optional)] side_offset: MaybeProp<f64>,
    #[prop(into, optional)] align: MaybeProp<String>,
    #[prop(into, optional)] align_offset: MaybeProp<f64>,
    #[prop(into, optional)] avoid_collisions: MaybeProp<bool>,
    #[prop(into, optional)] collision_padding: MaybeProp<f64>,
    #[prop(into, optional)] collision_boundary: MaybeProp<Vec<web_sys::Element>>,
    #[prop(into, optional)] sticky: MaybeProp<String>,
    #[prop(into, optional)] hide_when_detached: MaybeProp<bool>,
    #[prop(into, optional)] update_position_strategy: MaybeProp<String>,
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixTooltipPortal>
            <LeptixTooltipContent
                side=side
                side_offset=side_offset
                align=align
                align_offset=align_offset
                avoid_collisions=avoid_collisions
                collision_padding=collision_padding
                collision_boundary=collision_boundary
                sticky=sticky
                hide_when_detached=hide_when_detached
                update_position_strategy=update_position_strategy
                force_mount=force_mount
                as_child=as_child
                node_ref=node_ref
                attr:data-slot="tooltip-content"
                attr:class=move || cn!(
                    "cn-tooltip-content cn-tooltip-content-logical z-50 w-fit max-w-xs origin-(--transform-origin) bg-foreground text-background",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixTooltipContent>
        </LeptixTooltipPortal>
    }
}
