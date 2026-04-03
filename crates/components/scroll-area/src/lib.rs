pub use leptix_scroll_area::ScrollAreaType;
use leptix_scroll_area::{
    ScrollArea as LeptixScrollArea, ScrollAreaCorner as LeptixScrollAreaCorner,
    ScrollAreaScrollbar as LeptixScrollAreaScrollbar, ScrollAreaThumb as LeptixScrollAreaThumb,
    ScrollAreaViewport as LeptixScrollAreaViewport,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn ScrollArea(
    #[prop(into, optional)] r#type: Option<ScrollAreaType>,
    #[prop(into, optional)] dir: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let scroll_type = r#type.unwrap_or(ScrollAreaType::Hover);

    view! {
        <LeptixScrollArea
            r#type=scroll_type
            dir=dir
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="scroll-area"
            attr:class=move || cn!("cn-scroll-area relative", &class.get().unwrap_or_default())
        >
            <LeptixScrollAreaViewport
                attr:data-slot="scroll-area-viewport"
                attr:class="cn-scroll-area-viewport size-full rounded-[inherit] transition-[color,box-shadow] outline-none focus-visible:outline-1 focus-visible:ring-[3px] focus-visible:ring-ring/50"
            >
                {children.with_value(|children| children())}
            </LeptixScrollAreaViewport>
            <ScrollBar />
            <LeptixScrollAreaCorner />
        </LeptixScrollArea>
    }
}

#[component]
pub fn ScrollBar(
    #[prop(into, optional)] orientation: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixScrollAreaScrollbar
            orientation=orientation
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="scroll-area-scrollbar"
            attr:class=move || cn!(
                "cn-scroll-area-scrollbar flex touch-none p-px transition-colors select-none",
                &class.get().unwrap_or_default()
            )
        >
            <LeptixScrollAreaThumb
                attr:data-slot="scroll-area-thumb"
                attr:class="cn-scroll-area-thumb relative flex-1 bg-border"
            />
        </LeptixScrollAreaScrollbar>
    }
}
