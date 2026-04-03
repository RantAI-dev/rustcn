use leptix_toast::{
    Toast as LeptixToast, ToastAction as LeptixToastAction, ToastClose as LeptixToastClose,
    ToastDescription as LeptixToastDescription, ToastProvider as LeptixToastProvider,
    ToastTitle as LeptixToastTitle, ToastViewport as LeptixToastViewport,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn ToastProvider(
    #[prop(into, optional, default = 5000.into())] duration: MaybeProp<i32>,
    #[prop(into, optional)] swipe_direction: MaybeProp<String>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixToastProvider duration=duration swipe_direction=swipe_direction>
            {children.with_value(|children| children())}
        </LeptixToastProvider>
    }
}

#[component]
pub fn Toast(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] duration: MaybeProp<i32>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixToast
            open=open default_open=default_open on_open_change=on_open_change
            duration=duration as_child=as_child node_ref=node_ref
            attr:data-slot="toast"
            attr:class=move || cn!("cn-toast group/toast", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixToast>
    }
}

#[component]
pub fn ToastTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixToastTitle as_child=as_child node_ref=node_ref
            attr:data-slot="toast-title"
            attr:class=move || cn!("cn-toast-title", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixToastTitle>
    }
}

#[component]
pub fn ToastDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixToastDescription as_child=as_child node_ref=node_ref
            attr:data-slot="toast-description"
            attr:class=move || cn!("cn-toast-description", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixToastDescription>
    }
}

#[component]
pub fn ToastAction(
    #[prop(into)] alt_text: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixToastAction alt_text=alt_text as_child=as_child node_ref=node_ref
            attr:data-slot="toast-action"
            attr:class=move || cn!("cn-toast-action", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixToastAction>
    }
}

#[component]
pub fn ToastClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixToastClose as_child=as_child node_ref=node_ref
            attr:data-slot="toast-close"
            attr:class=move || cn!("cn-toast-close", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixToastClose>
    }
}

#[component]
pub fn ToastViewport(
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixToastViewport label=label as_child=as_child node_ref=node_ref
            attr:data-slot="toast-viewport"
            attr:class=move || cn!(
                "cn-toast-viewport fixed top-0 z-[100] flex max-h-screen w-full flex-col-reverse p-4 sm:bottom-0 sm:right-0 sm:top-auto sm:flex-col md:max-w-[420px]",
                &class.get().unwrap_or_default()
            )
        />
    }
}
