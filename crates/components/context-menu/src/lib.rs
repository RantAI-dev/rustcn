use leptix_context_menu::{
    ContextMenu as LeptixContextMenu, ContextMenuCheckboxItem as LeptixContextMenuCheckboxItem,
    ContextMenuContent as LeptixContextMenuContent, ContextMenuGroup as LeptixContextMenuGroup,
    ContextMenuItem as LeptixContextMenuItem,
    ContextMenuItemIndicator as LeptixContextMenuItemIndicator,
    ContextMenuLabel as LeptixContextMenuLabel, ContextMenuPortal as LeptixContextMenuPortal,
    ContextMenuRadioGroup as LeptixContextMenuRadioGroup,
    ContextMenuRadioItem as LeptixContextMenuRadioItem,
    ContextMenuSeparator as LeptixContextMenuSeparator,
    ContextMenuSub as LeptixContextMenuSub,
    ContextMenuSubContent as LeptixContextMenuSubContent,
    ContextMenuSubTrigger as LeptixContextMenuSubTrigger,
    ContextMenuTrigger as LeptixContextMenuTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn ContextMenu(
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixContextMenu on_open_change=on_open_change>
            {children.with_value(|children| children())}
        </LeptixContextMenu>
    }
}

#[component]
pub fn ContextMenuTrigger(
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixContextMenuTrigger disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-trigger"
            attr:class=move || cn!("cn-context-menu-trigger select-none", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixContextMenuTrigger>
    }
}

#[component]
pub fn ContextMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixContextMenuPortal>
            <LeptixContextMenuContent as_child=as_child node_ref=node_ref
                attr:data-slot="context-menu-content"
                attr:class=move || cn!(
                    "cn-context-menu-content cn-context-menu-content-logical cn-menu-target cn-menu-translucent z-50 min-w-36 max-h-(--available-height) origin-(--transform-origin) overflow-x-hidden overflow-y-auto outline-hidden",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixContextMenuContent>
        </LeptixContextMenuPortal>
    }
}

#[component]
pub fn ContextMenuItem(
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
        <LeptixContextMenuItem disabled=disabled on_select=on_select as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-item"
            attr:data-variant=variant
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-context-menu-item group/context-menu-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixContextMenuItem>
    }
}

#[component]
pub fn ContextMenuCheckboxItem(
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
        <LeptixContextMenuCheckboxItem checked=checked on_checked_change=on_checked_change
            disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-checkbox-item"
            attr:class=move || cn!("cn-context-menu-checkbox-item", &class.get().unwrap_or_default())
        >
            <span class="cn-context-menu-item-indicator pointer-events-none absolute right-2 flex items-center justify-center">
                <LeptixContextMenuItemIndicator />
            </span>
            {children.with_value(|children| children())}
        </LeptixContextMenuCheckboxItem>
    }
}

#[component]
pub fn ContextMenuRadioGroup(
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
        <LeptixContextMenuRadioGroup value=value on_value_change=on_value_change
            as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-radio-group"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixContextMenuRadioGroup>
    }
}

#[component]
pub fn ContextMenuRadioItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixContextMenuRadioItem value=value disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-radio-item"
            attr:class=move || cn!("cn-context-menu-radio-item", &class.get().unwrap_or_default())
        >
            <span class="cn-context-menu-item-indicator pointer-events-none absolute right-2 flex items-center justify-center">
                <LeptixContextMenuItemIndicator />
            </span>
            {children.with_value(|children| children())}
        </LeptixContextMenuRadioItem>
    }
}

#[component]
pub fn ContextMenuGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixContextMenuGroup as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-group"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixContextMenuGroup>
    }
}

#[component]
pub fn ContextMenuLabel(
    #[prop(into, optional)] inset: Option<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixContextMenuLabel as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-label"
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-context-menu-label", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixContextMenuLabel>
    }
}

#[component]
pub fn ContextMenuSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixContextMenuSeparator as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-separator"
            attr:class=move || cn!("cn-context-menu-separator", &class.get().unwrap_or_default())
        />
    }
}

#[component]
pub fn ContextMenuShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <span data-slot="context-menu-shortcut"
            class=move || cn!("cn-context-menu-shortcut", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </span>
    }
}

#[component]
pub fn ContextMenuSub(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixContextMenuSub open=open default_open=default_open on_open_change=on_open_change>
            {children.with_value(|children| children())}
        </LeptixContextMenuSub>
    }
}

#[component]
pub fn ContextMenuSubTrigger(
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] inset: Option<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixContextMenuSubTrigger disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-sub-trigger"
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-context-menu-sub-trigger", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixContextMenuSubTrigger>
    }
}

#[component]
pub fn ContextMenuSubContent(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixContextMenuSubContent force_mount=force_mount as_child=as_child node_ref=node_ref
            attr:data-slot="context-menu-sub-content"
            attr:class=move || cn!("cn-context-menu-sub-content", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixContextMenuSubContent>
    }
}
