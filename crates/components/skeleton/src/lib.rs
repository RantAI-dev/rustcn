use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Skeleton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <div
            node_ref=node_ref
            data-slot="skeleton"
            class=move || cn!("cn-skeleton animate-pulse", &class.get().unwrap_or_default())
        />
    }
}
