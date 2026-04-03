pub use leptix_accordion::AccordionType;
use leptix_accordion::{
    Accordion as LeptixAccordion, AccordionContent as LeptixAccordionContent,
    AccordionHeader as LeptixAccordionHeader, AccordionItem as LeptixAccordionItem,
    AccordionTrigger as LeptixAccordionTrigger,
};
use leptix_core::direction::Direction;
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Accordion(
    #[prop(into)] r#type: AccordionType,
    #[prop(into, optional)] value: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_value: MaybeProp<Vec<String>>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] collapsible: Option<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] orientation: MaybeProp<String>,
    #[prop(into, optional)] dir: MaybeProp<Direction>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_value_change = on_value_change.unwrap_or_else(|| Callback::new(|_| {}));
    let collapsible = collapsible.unwrap_or(false);

    view! {
        <LeptixAccordion
            r#type=r#type
            value=value
            default_value=default_value
            on_value_change=on_value_change
            collapsible=collapsible
            disabled=disabled
            orientation=orientation
            dir=dir
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="accordion"
            attr:class=move || cn!("cn-accordion flex w-full flex-col", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixAccordion>
    }
}

#[component]
pub fn AccordionItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAccordionItem
            value=value
            disabled=disabled
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="accordion-item"
            attr:class=move || cn!("cn-accordion-item", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixAccordionItem>
    }
}

#[component]
pub fn AccordionTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAccordionHeader>
            <LeptixAccordionTrigger
                as_child=as_child
                node_ref=node_ref
                attr:data-slot="accordion-trigger"
                attr:class=move || cn!(
                    "cn-accordion-trigger group/accordion-trigger relative flex flex-1 items-start justify-between border border-transparent transition-all outline-none aria-disabled:pointer-events-none aria-disabled:opacity-50",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixAccordionTrigger>
        </LeptixAccordionHeader>
    }
}

#[component]
pub fn AccordionContent(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixAccordionContent
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="accordion-content"
            attr:class="cn-accordion-content overflow-hidden"
        >
            <div class=move || cn!(
                "cn-accordion-content-inner [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground [&_p:not(:last-child)]:mb-4",
                &class.get().unwrap_or_default()
            )>
                {children.with_value(|children| children())}
            </div>
        </LeptixAccordionContent>
    }
}
