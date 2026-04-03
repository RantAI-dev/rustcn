use leptos::{ev, prelude::*};
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Textarea(
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_input: Option<Callback<ev::Event>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] rows: Option<u32>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <textarea
            node_ref=node_ref
            data-slot="textarea"
            placeholder=move || placeholder.get()
            prop:value=move || value.get().unwrap_or_default()
            disabled=move || disabled.get().unwrap_or(false)
            rows=rows
            on:input=move |ev| {
                if let Some(cb) = &on_input {
                    cb.run(ev);
                }
            }
            class=move || cn!(
                "cn-textarea flex field-sizing-content min-h-16 w-full outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50",
                &class.get().unwrap_or_default()
            )
        />
    }
}
