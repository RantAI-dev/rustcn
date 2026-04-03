use leptix_collapsible::{
    Collapsible as LeptixCollapsible, CollapsibleContent as LeptixCollapsibleContent,
    CollapsibleTrigger as LeptixCollapsibleTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Collapsible(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixCollapsible
            open=open
            default_open=default_open
            on_open_change=on_open_change
            disabled=disabled
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="collapsible"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixCollapsible>
    }
}

#[component]
pub fn CollapsibleTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixCollapsibleTrigger
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="collapsible-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixCollapsibleTrigger>
    }
}

#[component]
pub fn CollapsibleContent(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixCollapsibleContent
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="collapsible-content"
            attr:class=move || cn!("overflow-hidden", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixCollapsibleContent>
    }
}
