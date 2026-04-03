use leptix_otp_field::{
    OneTimePasswordField as LeptixOTPField,
    OneTimePasswordFieldHiddenInput as LeptixOTPFieldHiddenInput,
    OneTimePasswordFieldInput as LeptixOTPFieldInput,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn InputOTP(
    #[prop(into, optional, default = 6.into())] max_length: MaybeProp<usize>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] on_complete: Option<Callback<String>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_complete = on_complete.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixOTPField
            max_length=max_length default_value=default_value on_complete=on_complete
            disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="input-otp"
            attr:class=move || cn!(
                "cn-input-otp flex items-center has-disabled:opacity-50",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixOTPField>
    }
}

#[component]
pub fn InputOTPGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="input-otp-group"
            class=move || cn!("cn-input-otp-group flex items-center", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn InputOTPSlot(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixOTPFieldInput as_child=as_child node_ref=node_ref
            attr:data-slot="input-otp-slot"
            attr:class=move || cn!(
                "cn-input-otp-slot relative flex items-center justify-center",
                &class.get().unwrap_or_default()
            )
        />
    }
}

#[component]
pub fn InputOTPSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <div node_ref=node_ref data-slot="input-otp-separator" role="separator"
            class=move || cn!("cn-input-otp-separator flex items-center", &class.get().unwrap_or_default())
        >
            "-"
        </div>
    }
}

#[component]
pub fn InputOTPHiddenInput(
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! { <LeptixOTPFieldHiddenInput name=name node_ref=node_ref /> }
}
