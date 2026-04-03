use leptix_core::direction::Direction;
use leptix_menubar::{
    Menubar as LeptixMenubar, MenubarCheckboxItem as LeptixMenubarCheckboxItem,
    MenubarContent as LeptixMenubarContent, MenubarGroup as LeptixMenubarGroup,
    MenubarItem as LeptixMenubarItem, MenubarItemIndicator as LeptixMenubarItemIndicator,
    MenubarLabel as LeptixMenubarLabel, MenubarMenu as LeptixMenubarMenu,
    MenubarPortal as LeptixMenubarPortal, MenubarRadioGroup as LeptixMenubarRadioGroup,
    MenubarRadioItem as LeptixMenubarRadioItem, MenubarSeparator as LeptixMenubarSeparator,
    MenubarSub as LeptixMenubarSub, MenubarSubContent as LeptixMenubarSubContent,
    MenubarSubTrigger as LeptixMenubarSubTrigger, MenubarTrigger as LeptixMenubarTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Menubar(
    #[prop(into, optional)] dir: MaybeProp<Direction>,
    #[prop(into, optional)] r#loop: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubar dir=dir r#loop=r#loop as_child=as_child node_ref=node_ref
            attr:data-slot="menubar"
            attr:class=move || cn!(
                "cn-menubar flex items-center",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixMenubar>
    }
}

#[component]
pub fn MenubarMenu(
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarMenu>
            {children.with_value(|children| children())}
        </LeptixMenubarMenu>
    }
}

#[component]
pub fn MenubarTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarTrigger as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-trigger"
            attr:class=move || cn!(
                "cn-menubar-trigger flex items-center outline-hidden select-none",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixMenubarTrigger>
    }
}

#[component]
pub fn MenubarContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarPortal>
            <LeptixMenubarContent as_child=as_child node_ref=node_ref
                attr:data-slot="menubar-content"
                attr:class=move || cn!(
                    "cn-menubar-content cn-menubar-content-logical cn-menu-target cn-menu-translucent z-50 min-w-48 max-h-(--available-height) origin-(--transform-origin) overflow-x-hidden overflow-y-auto outline-hidden",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixMenubarContent>
        </LeptixMenubarPortal>
    }
}

#[component]
pub fn MenubarGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarGroup as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-group"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixMenubarGroup>
    }
}

#[component]
pub fn MenubarItem(
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] on_select: Option<Callback<()>>,
    #[prop(into, optional)] variant: Option<String>,
    #[prop(into, optional)] inset: Option<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_select = on_select.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixMenubarItem disabled=disabled on_select=on_select as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-item"
            attr:data-variant=variant
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-menubar-item", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixMenubarItem>
    }
}

#[component]
pub fn MenubarCheckboxItem(
    #[prop(into, optional)] checked: MaybeProp<bool>,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_checked_change = on_checked_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixMenubarCheckboxItem checked=checked on_checked_change=on_checked_change
            disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-checkbox-item"
            attr:class=move || cn!("cn-menubar-checkbox-item", &class.get().unwrap_or_default())
        >
            <span class="pointer-events-none absolute right-2 flex items-center justify-center">
                <LeptixMenubarItemIndicator />
            </span>
            {children.with_value(|children| children())}
        </LeptixMenubarCheckboxItem>
    }
}

#[component]
pub fn MenubarRadioGroup(
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_value_change = on_value_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixMenubarRadioGroup value=value on_value_change=on_value_change
            as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-radio-group"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixMenubarRadioGroup>
    }
}

#[component]
pub fn MenubarRadioItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarRadioItem value=value disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-radio-item"
            attr:class=move || cn!("cn-menubar-radio-item", &class.get().unwrap_or_default())
        >
            <span class="pointer-events-none absolute right-2 flex items-center justify-center">
                <LeptixMenubarItemIndicator />
            </span>
            {children.with_value(|children| children())}
        </LeptixMenubarRadioItem>
    }
}

#[component]
pub fn MenubarLabel(
    #[prop(into, optional)] inset: Option<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarLabel as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-label"
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-menubar-label", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixMenubarLabel>
    }
}

#[component]
pub fn MenubarSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixMenubarSeparator as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-separator"
            attr:class=move || cn!("cn-menubar-separator", &class.get().unwrap_or_default())
        />
    }
}

#[component]
pub fn MenubarShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <span data-slot="menubar-shortcut"
            class=move || cn!("cn-menubar-shortcut", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </span>
    }
}

#[component]
pub fn MenubarSub(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixMenubarSub open=open default_open=default_open on_open_change=on_open_change>
            {children.with_value(|children| children())}
        </LeptixMenubarSub>
    }
}

#[component]
pub fn MenubarSubTrigger(
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] inset: Option<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarSubTrigger disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-sub-trigger"
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-menubar-sub-trigger", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixMenubarSubTrigger>
    }
}

#[component]
pub fn MenubarSubContent(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixMenubarSubContent force_mount=force_mount as_child=as_child node_ref=node_ref
            attr:data-slot="menubar-sub-content"
            attr:class=move || cn!("cn-menubar-sub-content", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixMenubarSubContent>
    }
}
