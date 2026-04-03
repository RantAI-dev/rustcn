use leptix_aspect_ratio::AspectRatio as LeptixAspectRatio;
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;

#[component]
pub fn AspectRatio(
    #[prop(into, optional, default = 1.0.into())] ratio: Signal<f64>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAspectRatio
            ratio=ratio
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="aspect-ratio"
        >
            {children.with_value(|children| children())}
        </LeptixAspectRatio>
    }
}
