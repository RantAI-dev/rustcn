pub use leptix_toggle_group::ToggleGroupType;
use leptix_core::direction::Direction;
use leptix_toggle_group::{
    ToggleGroup as LeptixToggleGroup, ToggleGroupItem as LeptixToggleGroupItem,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::*;

// Re-export toggle variants so ToggleGroupItem can use them
pub use rustcn_toggle::{ToggleVariant, ToggleSize, ToggleClass};

#[component]
pub fn ToggleGroup(
    #[prop(into)] r#type: ToggleGroupType,
    #[prop(into, optional)] value: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_value: MaybeProp<Vec<String>>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] orientation: MaybeProp<String>,
    #[prop(into, optional)] dir: MaybeProp<Direction>,
    #[prop(into, optional)] r#loop: MaybeProp<bool>,
    #[prop(into, optional)] variant: Option<ToggleVariant>,
    #[prop(into, optional)] size: Option<ToggleSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_value_change = on_value_change.unwrap_or_else(|| Callback::new(|_| {}));
    let variant = variant.unwrap_or_default();
    let size = size.unwrap_or_default();
    let variant_class = variant.as_class().to_string();
    let size_class = size.as_class().to_string();

    view! {
        <LeptixToggleGroup
            r#type=r#type
            value=value
            default_value=default_value
            on_value_change=on_value_change
            disabled=disabled
            orientation=orientation
            dir=dir
            r#loop=r#loop
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="toggle-group"
            attr:data-variant=variant_class
            attr:data-size=size_class
            attr:class=move || cn!(
                "cn-toggle-group group/toggle-group flex w-fit flex-row items-center gap-1 data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixToggleGroup>
    }
}

#[component]
pub fn ToggleGroupItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] variant: Option<ToggleVariant>,
    #[prop(into, optional)] size: Option<ToggleSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    let toggle_class = ToggleClass {
        variant: variant.unwrap_or_default(),
        size: size.unwrap_or_default(),
    };
    let base_class = toggle_class.to_class();

    view! {
        <LeptixToggleGroupItem
            value=value
            disabled=disabled
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="toggle-group-item"
            attr:class=move || cn!(
                "cn-toggle-group-item shrink-0 focus:z-10 focus-visible:z-10",
                &base_class,
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixToggleGroupItem>
    }
}
