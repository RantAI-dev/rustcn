pub use leptix_checkbox::{CheckedState, CheckboxIndicator as LeptixCheckboxIndicator};
use leptix_checkbox::Checkbox as LeptixCheckbox;
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Checkbox(
    #[prop(into, optional)] checked: MaybeProp<CheckedState>,
    #[prop(into, optional)] default_checked: MaybeProp<CheckedState>,
    #[prop(into, optional)] on_checked_change: Option<Callback<CheckedState>>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] form: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    #[prop(optional)] children: Option<TypedChildrenFn<impl IntoView + 'static>>,
) -> impl IntoView {
    let children = children.map(|c| StoredValue::new(c.into_inner()));
    let on_checked_change = on_checked_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixCheckbox
            checked=checked
            default_checked=default_checked
            on_checked_change=on_checked_change
            name=name
            value=value
            required=required
            disabled=disabled
            form=form
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="checkbox"
            attr:class=move || cn!(
                "cn-checkbox peer relative shrink-0 outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed disabled:opacity-50",
                &class.get().unwrap_or_default()
            )
        >
            <CheckboxIndicator />
            {children.map(|c| c.with_value(|children| children()))}
        </LeptixCheckbox>
    }
}

#[component]
pub fn CheckboxIndicator(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixCheckboxIndicator
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="checkbox-indicator"
            attr:class=move || cn!(
                "cn-checkbox-indicator grid place-content-center text-current transition-none",
                &class.get().unwrap_or_default()
            )
        />
    }
}
