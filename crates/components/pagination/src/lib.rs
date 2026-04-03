use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Pagination(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <nav node_ref=node_ref data-slot="pagination" role="navigation" aria-label="pagination"
            class=move || cn!("cn-pagination mx-auto flex w-full justify-center", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </nav>
    }
}

#[component]
pub fn PaginationContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <ul node_ref=node_ref data-slot="pagination-content"
            class=move || cn!("cn-pagination-content flex items-center gap-1", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </ul>
    }
}

#[component]
pub fn PaginationItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <li node_ref=node_ref data-slot="pagination-item"
            class=move || cn!("cn-pagination-item", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </li>
    }
}

#[component]
pub fn PaginationLink(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] is_active: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <a node_ref=node_ref data-slot="pagination-link"
            href=move || href.get()
            data-active=move || is_active.get().unwrap_or(false).then_some("")
            aria-current=move || is_active.get().unwrap_or(false).then_some("page")
            class=move || cn!("cn-pagination-link", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </a>
    }
}

#[component]
pub fn PaginationPrevious(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <a node_ref=node_ref data-slot="pagination-previous"
            href=move || href.get()
            aria-label="Go to previous page"
            class=move || cn!("cn-pagination-previous gap-1 pl-2.5", &class.get().unwrap_or_default())
        >
            <span>"Previous"</span>
        </a>
    }
}

#[component]
pub fn PaginationNext(
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <a node_ref=node_ref data-slot="pagination-next"
            href=move || href.get()
            aria-label="Go to next page"
            class=move || cn!("cn-pagination-next gap-1 pr-2.5", &class.get().unwrap_or_default())
        >
            <span>"Next"</span>
        </a>
    }
}

#[component]
pub fn PaginationEllipsis(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <span node_ref=node_ref data-slot="pagination-ellipsis" aria-hidden="true"
            class=move || cn!("cn-pagination-ellipsis flex items-center justify-center", &class.get().unwrap_or_default())
        >
            "..."
            <span class="sr-only">"More pages"</span>
        </span>
    }
}
