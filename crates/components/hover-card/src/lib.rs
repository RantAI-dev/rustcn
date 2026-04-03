use leptix_hover_card::{
    HoverCard as LeptixHoverCard, HoverCardContent as LeptixHoverCardContent,
    HoverCardPortal as LeptixHoverCardPortal, HoverCardTrigger as LeptixHoverCardTrigger,
};
use leptos::{prelude::*, web_sys};
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn HoverCard(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional, default = 700.into())] open_delay: MaybeProp<i32>,
    #[prop(into, optional, default = 300.into())] close_delay: MaybeProp<i32>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixHoverCard
            open=open
            default_open=default_open
            on_open_change=on_open_change
            open_delay=open_delay
            close_delay=close_delay
        >
            {children.with_value(|children| children())}
        </LeptixHoverCard>
    }
}

#[component]
pub fn HoverCardTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixHoverCardTrigger
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="hover-card-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixHoverCardTrigger>
    }
}

#[component]
pub fn HoverCardContent(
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
    #[prop(into, optional)] on_open_auto_focus: Option<Callback<web_sys::Event>>,
    #[prop(into, optional)] on_close_auto_focus: Option<Callback<web_sys::Event>>,
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_auto_focus = on_open_auto_focus.unwrap_or_else(|| Callback::new(|_| {}));
    let on_close_auto_focus = on_close_auto_focus.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixHoverCardPortal>
            <LeptixHoverCardContent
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
                on_open_auto_focus=on_open_auto_focus
                on_close_auto_focus=on_close_auto_focus
                force_mount=force_mount
                as_child=as_child
                node_ref=node_ref
                attr:data-slot="hover-card-content"
                attr:class=move || cn!(
                    "cn-hover-card-content cn-hover-card-content-logical z-50 origin-(--transform-origin) outline-hidden",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixHoverCardContent>
        </LeptixHoverCardPortal>
    }
}
