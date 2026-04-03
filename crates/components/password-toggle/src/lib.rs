use leptix_password_toggle::{
    PasswordToggleField as LeptixPasswordToggleField,
    PasswordToggleFieldInput as LeptixPasswordToggleFieldInput,
    PasswordToggleFieldToggle as LeptixPasswordToggleFieldToggle,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn PasswordToggleField(
    #[prop(into, optional)] default_visible: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixPasswordToggleField default_visible=default_visible as_child=as_child node_ref=node_ref
            attr:data-slot="password-toggle-field"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixPasswordToggleField>
    }
}

#[component]
pub fn PasswordToggleFieldInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixPasswordToggleFieldInput as_child=as_child node_ref=node_ref
            attr:data-slot="password-toggle-field-input"
            attr:class=move || cn!(
                "cn-input w-full min-w-0 outline-none placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
                &class.get().unwrap_or_default()
            )
        />
    }
}

#[component]
pub fn PasswordToggleFieldToggle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixPasswordToggleFieldToggle as_child=as_child node_ref=node_ref
            attr:data-slot="password-toggle-field-toggle"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixPasswordToggleFieldToggle>
    }
}
