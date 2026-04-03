use leptix_form::{
    Form as LeptixForm, FormControl as LeptixFormControl, FormField as LeptixFormField,
    FormLabel as LeptixFormLabel, FormMessage as LeptixFormMessage,
    FormSubmit as LeptixFormSubmit,
};
use leptos::{prelude::*, web_sys};
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Form(
    #[prop(into, optional)] on_submit: Option<Callback<web_sys::Event>>,
    #[prop(into, optional)] on_clear_server_errors: Option<Callback<()>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_submit = on_submit.unwrap_or_else(|| Callback::new(|_| {}));
    let on_clear_server_errors = on_clear_server_errors.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixForm on_submit=on_submit on_clear_server_errors=on_clear_server_errors
            as_child=as_child node_ref=node_ref
            attr:data-slot="form"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixForm>
    }
}

#[component]
pub fn FormField(
    #[prop(into)] name: String,
    #[prop(into, optional)] server_invalid: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixFormField name=name server_invalid=server_invalid as_child=as_child node_ref=node_ref
            attr:data-slot="form-field"
            attr:class=move || cn!("cn-field", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixFormField>
    }
}

#[component]
pub fn FormLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixFormLabel as_child=as_child node_ref=node_ref
            attr:data-slot="form-label"
            attr:class=move || cn!("cn-field-title", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixFormLabel>
    }
}

#[component]
pub fn FormControl(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixFormControl as_child=as_child node_ref=node_ref
            attr:data-slot="form-control"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixFormControl>
    }
}

#[component]
pub fn FormMessage(
    #[prop(into, optional)] r#match: MaybeProp<String>,
    #[prop(into, optional)] force_match: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixFormMessage r#match=r#match force_match=force_match as_child=as_child node_ref=node_ref
            attr:data-slot="form-message"
            attr:class=move || cn!("cn-field-error", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixFormMessage>
    }
}

#[component]
pub fn FormSubmit(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixFormSubmit as_child=as_child node_ref=node_ref
            attr:data-slot="form-submit"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixFormSubmit>
    }
}
