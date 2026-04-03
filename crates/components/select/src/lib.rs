use leptix_select::{
    Select as LeptixSelect, SelectContent as LeptixSelectContent,
    SelectGroup as LeptixSelectGroup, SelectItem as LeptixSelectItem,
    SelectItemIndicator as LeptixSelectItemIndicator, SelectItemText as LeptixSelectItemText,
    SelectLabel as LeptixSelectLabel, SelectPortal as LeptixSelectPortal,
    SelectScrollDownButton as LeptixSelectScrollDownButton,
    SelectScrollUpButton as LeptixSelectScrollUpButton,
    SelectSeparator as LeptixSelectSeparator, SelectTrigger as LeptixSelectTrigger,
    SelectValue as LeptixSelectValue, SelectViewport as LeptixSelectViewport,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Select(
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    #[prop(into, optional)] form: MaybeProp<String>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_value_change = on_value_change.unwrap_or_else(|| Callback::new(|_| {}));
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixSelect
            value=value default_value=default_value on_value_change=on_value_change
            open=open on_open_change=on_open_change disabled=disabled name=name required=required
            form=form
        >
            {children.with_value(|children| children())}
        </LeptixSelect>
    }
}

#[component]
pub fn SelectTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixSelectTrigger as_child=as_child node_ref=node_ref
            attr:data-slot="select-trigger"
            attr:class=move || cn!(
                "cn-select-trigger flex w-full items-center justify-between whitespace-nowrap outline-none disabled:cursor-not-allowed disabled:opacity-50 [&>span]:line-clamp-1",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixSelectTrigger>
    }
}

#[component]
pub fn SelectValue(
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixSelectValue placeholder=placeholder as_child=as_child node_ref=node_ref
            attr:data-slot="select-value"
            attr:class=move || class.get().unwrap_or_default()
        />
    }
}

#[component]
pub fn SelectContent(
    #[prop(into, optional)] side: MaybeProp<String>,
    #[prop(into, optional)] side_offset: MaybeProp<f64>,
    #[prop(into, optional)] align: MaybeProp<String>,
    #[prop(into, optional)] align_offset: MaybeProp<f64>,
    #[prop(into, optional)] avoid_collisions: MaybeProp<bool>,
    #[prop(into, optional)] collision_padding: MaybeProp<f64>,
    #[prop(into, optional)] position: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixSelectPortal>
            <LeptixSelectContent
                side=side side_offset=side_offset align=align align_offset=align_offset
                avoid_collisions=avoid_collisions collision_padding=collision_padding
                position=position
                as_child=as_child node_ref=node_ref
                attr:data-slot="select-content"
                attr:class=move || cn!(
                    "cn-select-content relative z-50 max-h-72 min-w-32 overflow-hidden outline-hidden",
                    &class.get().unwrap_or_default()
                )
            >
                <SelectScrollUpButton />
                <LeptixSelectViewport
                    attr:data-slot="select-viewport"
                    attr:class="cn-select-viewport p-1"
                >
                    {children.with_value(|children| children())}
                </LeptixSelectViewport>
                <SelectScrollDownButton />
            </LeptixSelectContent>
        </LeptixSelectPortal>
    }
}

#[component]
pub fn SelectItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixSelectItem value=value disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="select-item"
            attr:class=move || cn!("cn-select-item", &class.get().unwrap_or_default())
        >
            <span class="absolute right-2 flex size-3.5 items-center justify-center">
                <LeptixSelectItemIndicator />
            </span>
            <LeptixSelectItemText>
                {children.with_value(|children| children())}
            </LeptixSelectItemText>
        </LeptixSelectItem>
    }
}

#[component]
pub fn SelectGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixSelectGroup as_child=as_child node_ref=node_ref
            attr:data-slot="select-group"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixSelectGroup>
    }
}

#[component]
pub fn SelectLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixSelectLabel as_child=as_child node_ref=node_ref
            attr:data-slot="select-label"
            attr:class=move || cn!("cn-select-label", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixSelectLabel>
    }
}

#[component]
pub fn SelectSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixSelectSeparator as_child=as_child node_ref=node_ref
            attr:data-slot="select-separator"
            attr:class=move || cn!("cn-select-separator", &class.get().unwrap_or_default())
        />
    }
}

#[component]
pub fn SelectScrollUpButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixSelectScrollUpButton as_child=as_child node_ref=node_ref
            attr:data-slot="select-scroll-up-button"
            attr:class=move || cn!(
                "cn-select-scroll-up-button flex cursor-default items-center justify-center py-1",
                &class.get().unwrap_or_default()
            )
        />
    }
}

#[component]
pub fn SelectScrollDownButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixSelectScrollDownButton as_child=as_child node_ref=node_ref
            attr:data-slot="select-scroll-down-button"
            attr:class=move || cn!(
                "cn-select-scroll-down-button flex cursor-default items-center justify-center py-1",
                &class.get().unwrap_or_default()
            )
        />
    }
}
