use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Breadcrumb(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <nav node_ref=node_ref data-slot="breadcrumb" aria-label="breadcrumb"
            class=move || cn!("cn-breadcrumb", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </nav>
    }
}

#[component]
pub fn BreadcrumbList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <ol node_ref=node_ref data-slot="breadcrumb-list"
            class=move || cn!(
                "cn-breadcrumb-list flex flex-wrap items-center break-words",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </ol>
    }
}

#[component]
pub fn BreadcrumbItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <li node_ref=node_ref data-slot="breadcrumb-item"
            class=move || cn!("cn-breadcrumb-item inline-flex items-center", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </li>
    }
}

#[component]
pub fn BreadcrumbLink(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <a node_ref=node_ref data-slot="breadcrumb-link"
            href=move || href.get()
            class=move || cn!("cn-breadcrumb-link", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </a>
    }
}

#[component]
pub fn BreadcrumbPage(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <span node_ref=node_ref data-slot="breadcrumb-page"
            role="link" aria-disabled="true" aria-current="page"
            class=move || cn!("cn-breadcrumb-page", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </span>
    }
}

#[component]
pub fn BreadcrumbSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    #[prop(optional)] children: Option<TypedChildrenFn<impl IntoView + 'static>>,
) -> impl IntoView {
    let children = children.map(|c| StoredValue::new(c.into_inner()));
    view! {
        <li node_ref=node_ref data-slot="breadcrumb-separator" role="presentation" aria-hidden="true"
            class=move || cn!("cn-breadcrumb-separator [&>svg]:size-3.5", &class.get().unwrap_or_default())
        >
            {match children {
                Some(c) => c.with_value(|children| children()).into_any(),
                None => view! { <span>"/"</span> }.into_any(),
            }}
        </li>
    }
}

#[component]
pub fn BreadcrumbEllipsis(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <span node_ref=node_ref data-slot="breadcrumb-ellipsis" role="presentation" aria-hidden="true"
            class=move || cn!("cn-breadcrumb-ellipsis flex items-center justify-center", &class.get().unwrap_or_default())
        >
            "..."
            <span class="sr-only">"More"</span>
        </span>
    }
}
