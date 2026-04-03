use leptix_label::Label as LeptixLabel;
use leptos::{ev::MouseEvent, prelude::*};
use leptos_maybe_callback::MaybeCallback;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Label(
    #[prop(into, optional)] on_mouse_down: MaybeCallback<MouseEvent>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixLabel
            on_mouse_down=on_mouse_down
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="label"
            attr:class=move || cn!(
                "cn-label flex items-center select-none group-data-[disabled=true]:pointer-events-none peer-disabled:cursor-not-allowed",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixLabel>
    }
}
