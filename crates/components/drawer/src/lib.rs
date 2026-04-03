use leptix_dialog::{
    Dialog as LeptixDialog, DialogClose as LeptixDialogClose,
    DialogContent as LeptixDialogContent, DialogDescription as LeptixDialogDescription,
    DialogOverlay as LeptixDialogOverlay, DialogPortal as LeptixDialogPortal,
    DialogTitle as LeptixDialogTitle, DialogTrigger as LeptixDialogTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Drawer(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixDialog open=open default_open=default_open on_open_change=on_open_change>
            {children.with_value(|children| children())}
        </LeptixDialog>
    }
}

#[component]
pub fn DrawerTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDialogTrigger as_child=as_child node_ref=node_ref
            attr:data-slot="drawer-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixDialogTrigger>
    }
}

#[component]
pub fn DrawerClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDialogClose as_child=as_child node_ref=node_ref
            attr:data-slot="drawer-close"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixDialogClose>
    }
}

#[component]
pub fn DrawerOverlay(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixDialogOverlay as_child=as_child node_ref=node_ref
            attr:data-slot="drawer-overlay"
            attr:class=move || cn!("cn-drawer-overlay fixed inset-0 z-50", &class.get().unwrap_or_default())
        />
    }
}

#[component]
pub fn DrawerContent(
    #[prop(into, optional)] direction: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let direction = direction.unwrap_or_else(|| "bottom".into());
    view! {
        <LeptixDialogPortal>
            <DrawerOverlay />
            <LeptixDialogContent as_child=as_child node_ref=node_ref
                attr:data-slot="drawer-content"
                attr:data-vaul-drawer-direction=direction.clone()
                attr:class=move || cn!("cn-drawer-content group/drawer-content fixed z-50", &class.get().unwrap_or_default())
            >
                <div class="cn-drawer-handle mx-auto hidden shrink-0 group-data-[vaul-drawer-direction=bottom]/drawer-content:block" data-slot="drawer-handle" />
                {children.with_value(|children| children())}
            </LeptixDialogContent>
        </LeptixDialogPortal>
    }
}

#[component]
pub fn DrawerHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="drawer-header"
            class=move || cn!("cn-drawer-header flex flex-col", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn DrawerFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="drawer-footer"
            class=move || cn!("cn-drawer-footer mt-auto flex flex-col", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn DrawerTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDialogTitle as_child=as_child node_ref=node_ref
            attr:data-slot="drawer-title"
            attr:class=move || cn!("cn-drawer-title cn-font-heading", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogTitle>
    }
}

#[component]
pub fn DrawerDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDialogDescription as_child=as_child node_ref=node_ref
            attr:data-slot="drawer-description"
            attr:class=move || cn!("cn-drawer-description", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogDescription>
    }
}
