use leptix_switch::{Switch as LeptixSwitch, SwitchThumb as LeptixSwitchThumb};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SwitchSize {
    Sm,
    #[default]
    Default,
}

impl SwitchSize {
    fn as_str(&self) -> &'static str {
        match self {
            SwitchSize::Sm => "sm",
            SwitchSize::Default => "default",
        }
    }
}

#[component]
pub fn Switch(
    #[prop(into, optional)] checked: MaybeProp<bool>,
    #[prop(into, optional)] default_checked: MaybeProp<bool>,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] form: MaybeProp<String>,
    #[prop(into, optional)] size: Option<SwitchSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    let size = size.unwrap_or_default();
    let on_checked_change = on_checked_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixSwitch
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
            attr:data-slot="switch"
            attr:data-size=size.as_str()
            attr:class=move || cn!(
                "cn-switch peer group/switch relative inline-flex items-center transition-all outline-none after:absolute after:-inset-x-3 after:-inset-y-2 data-[disabled]:cursor-not-allowed data-[disabled]:opacity-50",
                &class.get().unwrap_or_default()
            )
        >
            <LeptixSwitchThumb
                attr:data-slot="switch-thumb"
                attr:class="cn-switch-thumb pointer-events-none block ring-0 transition-transform"
            />
        </LeptixSwitch>
    }
}
