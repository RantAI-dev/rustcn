use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::*;

#[derive(TwVariant)]
pub enum AlertVariant {
    #[tw(default, class = "cn-alert-variant-default")]
    Default,
    #[tw(class = "cn-alert-variant-destructive")]
    Destructive,
}

#[derive(TwClass)]
#[tw(class = "cn-alert group/alert relative w-full")]
pub struct AlertClass {
    pub variant: AlertVariant,
}

#[component]
pub fn Alert(
    #[prop(into, optional)] variant: Option<AlertVariant>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    let alert_class = AlertClass {
        variant: variant.unwrap_or_default(),
    };

    let base_class = alert_class.to_class();

    view! {
        <div
            node_ref=node_ref
            data-slot="alert"
            role="alert"
            class=move || cn!(&base_class, &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn AlertTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="alert-title"
            class=move || cn!(
                "cn-alert-title cn-font-heading [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn AlertDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="alert-description"
            class=move || cn!(
                "cn-alert-description [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn AlertAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="alert-action"
            class=move || cn!("cn-alert-action", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}
