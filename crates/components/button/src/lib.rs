use leptix_core::primitive::Primitive;
use leptos::{html, prelude::*};
use leptos_node_ref::AnyNodeRef;
use rustcn_core::*;

#[derive(TwVariant)]
pub enum ButtonVariant {
    #[tw(default, class = "cn-button-variant-default")]
    Default,
    #[tw(class = "cn-button-variant-outline")]
    Outline,
    #[tw(class = "cn-button-variant-secondary")]
    Secondary,
    #[tw(class = "cn-button-variant-ghost")]
    Ghost,
    #[tw(class = "cn-button-variant-destructive")]
    Destructive,
    #[tw(class = "cn-button-variant-link")]
    Link,
}

#[derive(TwVariant)]
pub enum ButtonSize {
    #[tw(class = "cn-button-size-xs")]
    Xs,
    #[tw(class = "cn-button-size-sm")]
    Sm,
    #[tw(default, class = "cn-button-size-default")]
    Default,
    #[tw(class = "cn-button-size-lg")]
    Lg,
    #[tw(class = "cn-button-size-icon")]
    Icon,
    #[tw(class = "cn-button-size-icon-xs")]
    IconXs,
    #[tw(class = "cn-button-size-icon-sm")]
    IconSm,
    #[tw(class = "cn-button-size-icon-lg")]
    IconLg,
}

#[derive(TwClass)]
#[tw(
    class = "cn-button group/button inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-all outline-none select-none disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0"
)]
pub struct ButtonClass {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
}

#[component]
pub fn Button(
    #[prop(into, optional)] variant: Option<ButtonVariant>,
    #[prop(into, optional)] size: Option<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] r#type: Option<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    let btn_class = ButtonClass {
        variant: variant.unwrap_or_default(),
        size: size.unwrap_or_default(),
    };

    let base_class = btn_class.to_class();

    view! {
        <Primitive
            element=html::button
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="button"
            attr:r#type=r#type.unwrap_or_else(|| "button".into())
            attr:disabled=move || disabled.get().unwrap_or(false).then_some("")
            attr:class=move || cn!(&base_class, &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </Primitive>
    }
}
