use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Kbd(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <kbd node_ref=node_ref data-slot="kbd"
            class=move || cn!(
                "cn-kbd pointer-events-none inline-flex items-center justify-center select-none",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </kbd>
    }
}

#[component]
pub fn KbdGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <kbd node_ref=node_ref data-slot="kbd-group"
            class=move || cn!("cn-kbd-group inline-flex items-center", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </kbd>
    }
}
