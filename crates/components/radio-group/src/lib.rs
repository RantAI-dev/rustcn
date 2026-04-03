pub use leptix_radio_group::RadioGroupIndicator as LeptixRadioGroupIndicator;
use leptix_core::direction::Direction;
use leptix_radio_group::{
    RadioGroup as LeptixRadioGroup, RadioGroupItem as LeptixRadioGroupItem,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn RadioGroup(
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] orientation: MaybeProp<String>,
    #[prop(into, optional)] dir: MaybeProp<Direction>,
    #[prop(into, optional)] r#loop: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_value_change = on_value_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixRadioGroup
            value=value
            default_value=default_value
            on_value_change=on_value_change
            name=name
            required=required
            disabled=disabled
            orientation=orientation
            dir=dir
            r#loop=r#loop
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="radio-group"
            attr:class=move || cn!("cn-radio-group w-full", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixRadioGroup>
    }
}

#[component]
pub fn RadioGroupItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    #[prop(optional)] children: Option<TypedChildrenFn<impl IntoView + 'static>>,
) -> impl IntoView {
    let children = children.map(|c| StoredValue::new(c.into_inner()));

    view! {
        <LeptixRadioGroupItem
            value=value
            disabled=disabled
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="radio-group-item"
            attr:class=move || cn!(
                "cn-radio-group-item group/radio-group-item peer relative aspect-square shrink-0 border outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed disabled:opacity-50",
                &class.get().unwrap_or_default()
            )
        >
            <LeptixRadioGroupIndicator
                attr:data-slot="radio-group-indicator"
                attr:class="cn-radio-group-indicator"
            >
                <span class="cn-radio-group-indicator-icon" />
            </LeptixRadioGroupIndicator>
            {children.map(|c| c.with_value(|children| children()))}
        </LeptixRadioGroupItem>
    }
}

#[component]
pub fn RadioGroupIndicator(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixRadioGroupIndicator
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="radio-group-indicator"
            attr:class=move || cn!("cn-radio-group-indicator", &class.get().unwrap_or_default())
        />
    }
}
