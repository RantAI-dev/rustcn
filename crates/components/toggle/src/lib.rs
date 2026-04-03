use leptix_toggle::Toggle as LeptixToggle;
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::*;

#[derive(TwVariant)]
pub enum ToggleVariant {
    #[tw(default, class = "cn-toggle-variant-default")]
    Default,
    #[tw(class = "cn-toggle-variant-outline")]
    Outline,
}

#[derive(TwVariant)]
pub enum ToggleSize {
    #[tw(default, class = "cn-toggle-size-default")]
    Default,
    #[tw(class = "cn-toggle-size-sm")]
    Sm,
    #[tw(class = "cn-toggle-size-lg")]
    Lg,
}

#[derive(TwClass)]
#[tw(
    class = "cn-toggle group/toggle inline-flex items-center justify-center whitespace-nowrap outline-none hover:bg-muted focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0"
)]
pub struct ToggleClass {
    pub variant: ToggleVariant,
    pub size: ToggleSize,
}

#[component]
pub fn Toggle(
    #[prop(into, optional)] pressed: MaybeProp<bool>,
    #[prop(into, optional)] default_pressed: MaybeProp<bool>,
    #[prop(into, optional)] on_pressed_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] variant: Option<ToggleVariant>,
    #[prop(into, optional)] size: Option<ToggleSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_pressed_change = on_pressed_change.unwrap_or_else(|| Callback::new(|_| {}));

    let toggle_class = ToggleClass {
        variant: variant.unwrap_or_default(),
        size: size.unwrap_or_default(),
    };

    let base_class = toggle_class.to_class();

    view! {
        <LeptixToggle
            pressed=pressed
            default_pressed=default_pressed
            on_pressed_change=on_pressed_change
            disabled=disabled
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="toggle"
            attr:class=move || cn!(&base_class, &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixToggle>
    }
}
