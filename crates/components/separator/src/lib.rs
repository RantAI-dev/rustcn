pub use leptix_separator::Orientation;
use leptix_separator::Separator as LeptixSeparator;
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Separator(
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    #[prop(into, optional)] decorative: MaybeProp<bool>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixSeparator
            orientation=orientation
            decorative=decorative
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="separator"
            attr:class=move || cn!(
                "cn-separator shrink-0 bg-border data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full data-[orientation=vertical]:w-px data-[orientation=vertical]:self-stretch",
                &class.get().unwrap_or_default()
            )
        />
    }
}
