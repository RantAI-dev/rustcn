use leptix_popover::{
    Popover as LeptixPopover, PopoverClose as LeptixPopoverClose,
    PopoverContent as LeptixPopoverContent, PopoverPortal as LeptixPopoverPortal,
    PopoverTrigger as LeptixPopoverTrigger,
};
use leptos::{prelude::*, web_sys};
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Popover(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixPopover
            open=open
            default_open=default_open
            on_open_change=on_open_change
        >
            {children.with_value(|children| children())}
        </LeptixPopover>
    }
}

#[component]
pub fn PopoverTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixPopoverTrigger
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="popover-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixPopoverTrigger>
    }
}

#[component]
pub fn PopoverContent(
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
        <LeptixPopoverPortal>
            <LeptixPopoverContent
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
                attr:data-slot="popover-content"
                attr:class=move || cn!(
                    "cn-popover-content cn-popover-content-logical z-50 w-72 origin-(--transform-origin) outline-hidden",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixPopoverContent>
        </LeptixPopoverPortal>
    }
}

#[component]
pub fn PopoverClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixPopoverClose
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="popover-close"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixPopoverClose>
    }
}

#[component]
pub fn PopoverHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="popover-header"
            class=move || cn!("cn-popover-header", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn PopoverTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="popover-title"
            class=move || cn!("cn-popover-title cn-font-heading", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn PopoverDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="popover-description"
            class=move || cn!("cn-popover-description", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}
