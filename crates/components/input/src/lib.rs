use leptos::{ev, prelude::*};
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Input(
    #[prop(into, optional)] r#type: Option<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_input: Option<Callback<ev::Event>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    let input_type = r#type.unwrap_or_else(|| "text".into());

    view! {
        <input
            node_ref=node_ref
            data-slot="input"
            type=input_type
            placeholder=move || placeholder.get()
            prop:value=move || value.get().unwrap_or_default()
            disabled=move || disabled.get().unwrap_or(false)
            on:input=move |ev| {
                if let Some(cb) = &on_input {
                    cb.run(ev);
                }
            }
            class=move || cn!(
                "cn-input w-full min-w-0 outline-none file:inline-flex file:border-0 file:bg-transparent file:text-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
                &class.get().unwrap_or_default()
            )
        />
    }
}
