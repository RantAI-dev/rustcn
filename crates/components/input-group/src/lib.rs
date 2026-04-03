use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn InputGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div node_ref=node_ref data-slot="input-group" role="group"
            class=move || cn!(
                "cn-input-group relative flex w-full min-w-0 items-center outline-none has-[>textarea]:h-auto",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum InputGroupAddonAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl InputGroupAddonAlign {
    fn as_str(&self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }
}

#[component]
pub fn InputGroupAddon(
    #[prop(into, optional)] align: Option<InputGroupAddonAlign>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let align = align.unwrap_or_default();
    view! {
        <div node_ref=node_ref data-slot="input-group-addon" data-align=align.as_str()
            class=move || cn!(
                "cn-input-group-addon flex cursor-text items-center justify-center select-none",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn InputGroupText(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <span node_ref=node_ref data-slot="input-group-text"
            class=move || cn!(
                "cn-input-group-text flex items-center [&_svg]:pointer-events-none",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </span>
    }
}
