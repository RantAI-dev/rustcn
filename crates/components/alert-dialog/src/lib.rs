use leptix_alert_dialog::{
    AlertDialog as LeptixAlertDialog, AlertDialogAction as LeptixAlertDialogAction,
    AlertDialogCancel as LeptixAlertDialogCancel,
    AlertDialogContent as LeptixAlertDialogContent,
    AlertDialogDescription as LeptixAlertDialogDescription,
    AlertDialogOverlay as LeptixAlertDialogOverlay,
    AlertDialogPortal as LeptixAlertDialogPortal,
    AlertDialogTitle as LeptixAlertDialogTitle,
    AlertDialogTrigger as LeptixAlertDialogTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn AlertDialog(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixAlertDialog
            open=open
            default_open=default_open
            on_open_change=on_open_change
        >
            {children.with_value(|children| children())}
        </LeptixAlertDialog>
    }
}

#[component]
pub fn AlertDialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAlertDialogTrigger
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="alert-dialog-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixAlertDialogTrigger>
    }
}

#[component]
pub fn AlertDialogOverlay(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixAlertDialogOverlay
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="alert-dialog-overlay"
            attr:class=move || cn!("cn-alert-dialog-overlay fixed inset-0 isolate z-50", &class.get().unwrap_or_default())
        />
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum AlertDialogSize {
    #[default]
    Default,
    Sm,
}

impl AlertDialogSize {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

#[component]
pub fn AlertDialogContent(
    #[prop(into, optional)] size: Option<AlertDialogSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let size = size.unwrap_or_default();

    view! {
        <LeptixAlertDialogPortal>
            <AlertDialogOverlay />
            <LeptixAlertDialogContent
                as_child=as_child
                node_ref=node_ref
                attr:data-slot="alert-dialog-content"
                attr:data-size=size.as_str()
                attr:class=move || cn!(
                    "cn-alert-dialog-content group/alert-dialog-content fixed top-1/2 left-1/2 z-50 grid w-full -translate-x-1/2 -translate-y-1/2 outline-none",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixAlertDialogContent>
        </LeptixAlertDialogPortal>
    }
}

#[component]
pub fn AlertDialogHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="alert-dialog-header"
            class=move || cn!("cn-alert-dialog-header", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn AlertDialogFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="alert-dialog-footer"
            class=move || cn!(
                "cn-alert-dialog-footer flex flex-col-reverse gap-2 group-data-[size=sm]/alert-dialog-content:grid group-data-[size=sm]/alert-dialog-content:grid-cols-2 sm:flex-row sm:justify-end",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn AlertDialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAlertDialogTitle
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="alert-dialog-title"
            attr:class=move || cn!("cn-alert-dialog-title cn-font-heading", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixAlertDialogTitle>
    }
}

#[component]
pub fn AlertDialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAlertDialogDescription
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="alert-dialog-description"
            attr:class=move || cn!("cn-alert-dialog-description", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixAlertDialogDescription>
    }
}

#[component]
pub fn AlertDialogAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAlertDialogAction
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="alert-dialog-action"
            attr:class=move || cn!("cn-alert-dialog-action", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixAlertDialogAction>
    }
}

#[component]
pub fn AlertDialogCancel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAlertDialogCancel
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="alert-dialog-cancel"
            attr:class=move || cn!("cn-alert-dialog-cancel", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixAlertDialogCancel>
    }
}

#[component]
pub fn AlertDialogMedia(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="alert-dialog-media"
            class=move || cn!("cn-alert-dialog-media", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}
