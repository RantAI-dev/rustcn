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
pub fn Dialog(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixDialog
            open=open
            default_open=default_open
            on_open_change=on_open_change
        >
            {children.with_value(|children| children())}
        </LeptixDialog>
    }
}

#[component]
pub fn DialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogTrigger
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="dialog-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixDialogTrigger>
    }
}

#[component]
pub fn DialogOverlay(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixDialogOverlay
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="dialog-overlay"
            attr:class=move || cn!("cn-dialog-overlay fixed inset-0 isolate z-50", &class.get().unwrap_or_default())
        />
    }
}

#[component]
pub fn DialogContent(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogPortal>
            <DialogOverlay />
            <LeptixDialogContent
                force_mount=force_mount
                as_child=as_child
                node_ref=node_ref
                attr:data-slot="dialog-content"
                attr:class=move || cn!(
                    "cn-dialog-content fixed top-1/2 left-1/2 z-50 w-full -translate-x-1/2 -translate-y-1/2 outline-none",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixDialogContent>
        </LeptixDialogPortal>
    }
}

#[component]
pub fn DialogClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogClose
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="dialog-close"
            attr:class=move || cn!("cn-dialog-close", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogClose>
    }
}

#[component]
pub fn DialogHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="dialog-header"
            class=move || cn!("cn-dialog-header flex flex-col", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn DialogFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="dialog-footer"
            class=move || cn!(
                "cn-dialog-footer flex flex-col-reverse gap-2 sm:flex-row sm:justify-end",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn DialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogTitle
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="dialog-title"
            attr:class=move || cn!("cn-dialog-title cn-font-heading", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogTitle>
    }
}

#[component]
pub fn DialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogDescription
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="dialog-description"
            attr:class=move || cn!("cn-dialog-description", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogDescription>
    }
}
