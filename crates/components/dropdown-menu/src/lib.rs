use leptix_core::direction::Direction;
use leptix_dropdown_menu::{
    DropdownMenu as LeptixDropdownMenu, DropdownMenuCheckboxItem as LeptixDropdownMenuCheckboxItem,
    DropdownMenuContent as LeptixDropdownMenuContent,
    DropdownMenuGroup as LeptixDropdownMenuGroup,
    DropdownMenuItem as LeptixDropdownMenuItem,
    DropdownMenuItemIndicator as LeptixDropdownMenuItemIndicator,
    DropdownMenuLabel as LeptixDropdownMenuLabel,
    DropdownMenuPortal as LeptixDropdownMenuPortal,
    DropdownMenuRadioGroup as LeptixDropdownMenuRadioGroup,
    DropdownMenuRadioItem as LeptixDropdownMenuRadioItem,
    DropdownMenuSeparator as LeptixDropdownMenuSeparator,
    DropdownMenuSub as LeptixDropdownMenuSub,
    DropdownMenuSubContent as LeptixDropdownMenuSubContent,
    DropdownMenuSubTrigger as LeptixDropdownMenuSubTrigger,
    DropdownMenuTrigger as LeptixDropdownMenuTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn DropdownMenu(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] dir: MaybeProp<Direction>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixDropdownMenu open=open default_open=default_open on_open_change=on_open_change dir=dir>
            {children.with_value(|children| children())}
        </LeptixDropdownMenu>
    }
}

#[component]
pub fn DropdownMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDropdownMenuTrigger as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixDropdownMenuTrigger>
    }
}

#[component]
pub fn DropdownMenuContent(
    #[prop(into, optional)] side: MaybeProp<String>,
    #[prop(into, optional)] side_offset: MaybeProp<f64>,
    #[prop(into, optional)] align: MaybeProp<String>,
    #[prop(into, optional)] align_offset: MaybeProp<f64>,
    #[prop(into, optional)] avoid_collisions: MaybeProp<bool>,
    #[prop(into, optional)] collision_padding: MaybeProp<f64>,
    #[prop(into, optional)] r#loop: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDropdownMenuPortal>
            <LeptixDropdownMenuContent
                side=side side_offset=side_offset align=align align_offset=align_offset
                avoid_collisions=avoid_collisions collision_padding=collision_padding
                r#loop=r#loop as_child=as_child node_ref=node_ref
                attr:data-slot="dropdown-menu-content"
                attr:class=move || cn!(
                    "cn-dropdown-menu-content cn-dropdown-menu-content-logical cn-menu-target cn-menu-translucent z-50 max-h-(--available-height) min-w-32 origin-(--transform-origin) overflow-x-hidden overflow-y-auto outline-hidden",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixDropdownMenuContent>
        </LeptixDropdownMenuPortal>
    }
}

#[component]
pub fn DropdownMenuGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDropdownMenuGroup as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-group"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixDropdownMenuGroup>
    }
}

#[component]
pub fn DropdownMenuItem(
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
        <LeptixDropdownMenuItem disabled=disabled on_select=on_select as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-item"
            attr:data-variant=variant
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-dropdown-menu-item group/dropdown-menu-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDropdownMenuItem>
    }
}

#[component]
pub fn DropdownMenuCheckboxItem(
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
        <LeptixDropdownMenuCheckboxItem checked=checked on_checked_change=on_checked_change
            disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-checkbox-item"
            attr:class=move || cn!("cn-dropdown-menu-checkbox-item", &class.get().unwrap_or_default())
        >
            <span class="cn-dropdown-menu-item-indicator pointer-events-none absolute right-2 flex items-center justify-center">
                <LeptixDropdownMenuItemIndicator />
            </span>
            {children.with_value(|children| children())}
        </LeptixDropdownMenuCheckboxItem>
    }
}

#[component]
pub fn DropdownMenuRadioGroup(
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
        <LeptixDropdownMenuRadioGroup value=value on_value_change=on_value_change
            as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-radio-group"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixDropdownMenuRadioGroup>
    }
}

#[component]
pub fn DropdownMenuRadioItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDropdownMenuRadioItem value=value disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-radio-item"
            attr:class=move || cn!("cn-dropdown-menu-radio-item", &class.get().unwrap_or_default())
        >
            <span class="cn-dropdown-menu-item-indicator pointer-events-none absolute right-2 flex items-center justify-center">
                <LeptixDropdownMenuItemIndicator />
            </span>
            {children.with_value(|children| children())}
        </LeptixDropdownMenuRadioItem>
    }
}

#[component]
pub fn DropdownMenuLabel(
    #[prop(into, optional)] inset: Option<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDropdownMenuLabel as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-label"
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-dropdown-menu-label", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDropdownMenuLabel>
    }
}

#[component]
pub fn DropdownMenuSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixDropdownMenuSeparator as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-separator"
            attr:class=move || cn!("cn-dropdown-menu-separator", &class.get().unwrap_or_default())
        />
    }
}

#[component]
pub fn DropdownMenuShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <span data-slot="dropdown-menu-shortcut"
            class=move || cn!("cn-dropdown-menu-shortcut", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </span>
    }
}

#[component]
pub fn DropdownMenuSub(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixDropdownMenuSub open=open default_open=default_open on_open_change=on_open_change>
            {children.with_value(|children| children())}
        </LeptixDropdownMenuSub>
    }
}

#[component]
pub fn DropdownMenuSubTrigger(
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] inset: Option<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDropdownMenuSubTrigger disabled=disabled as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-sub-trigger"
            attr:data-inset=inset.unwrap_or(false).then_some("")
            attr:class=move || cn!("cn-dropdown-menu-sub-trigger", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDropdownMenuSubTrigger>
    }
}

#[component]
pub fn DropdownMenuSubContent(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixDropdownMenuSubContent force_mount=force_mount as_child=as_child node_ref=node_ref
            attr:data-slot="dropdown-menu-sub-content"
            attr:class=move || cn!("cn-dropdown-menu-sub-content", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDropdownMenuSubContent>
    }
}
