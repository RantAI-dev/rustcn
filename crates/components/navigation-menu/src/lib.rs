use leptix_core::direction::Direction;
use leptix_navigation_menu::{
    NavigationMenu as LeptixNavigationMenu,
    NavigationMenuContent as LeptixNavigationMenuContent,
    NavigationMenuIndicator as LeptixNavigationMenuIndicator,
    NavigationMenuItem as LeptixNavigationMenuItem,
    NavigationMenuLink as LeptixNavigationMenuLink,
    NavigationMenuList as LeptixNavigationMenuList,
    NavigationMenuTrigger as LeptixNavigationMenuTrigger,
    NavigationMenuViewport as LeptixNavigationMenuViewport,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn NavigationMenu(
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] orientation: MaybeProp<String>,
    #[prop(into, optional)] dir: MaybeProp<Direction>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_value_change = on_value_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixNavigationMenu
            value=value default_value=default_value on_value_change=on_value_change
            orientation=orientation dir=dir as_child=as_child node_ref=node_ref
            attr:data-slot="navigation-menu"
            attr:class=move || cn!(
                "cn-navigation-menu group/navigation-menu relative flex max-w-max flex-1 items-center justify-center",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
            <NavigationMenuViewport />
        </LeptixNavigationMenu>
    }
}

#[component]
pub fn NavigationMenuList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixNavigationMenuList as_child=as_child node_ref=node_ref
            attr:data-slot="navigation-menu-list"
            attr:class=move || cn!(
                "cn-navigation-menu-list group flex flex-1 list-none items-center justify-center gap-1",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixNavigationMenuList>
    }
}

#[component]
pub fn NavigationMenuItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixNavigationMenuItem as_child=as_child node_ref=node_ref
            attr:data-slot="navigation-menu-item"
            attr:class=move || cn!("cn-navigation-menu-item relative", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixNavigationMenuItem>
    }
}

#[component]
pub fn NavigationMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixNavigationMenuTrigger as_child=as_child node_ref=node_ref
            attr:data-slot="navigation-menu-trigger"
            attr:class=move || cn!("cn-navigation-menu-trigger", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixNavigationMenuTrigger>
    }
}

#[component]
pub fn NavigationMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <LeptixNavigationMenuContent as_child=as_child node_ref=node_ref
            attr:data-slot="navigation-menu-content"
            attr:class=move || cn!("cn-navigation-menu-content", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixNavigationMenuContent>
    }
}

#[component]
pub fn NavigationMenuLink(
    #[prop(into, optional)] active: MaybeProp<bool>,
    #[prop(into, optional)] on_select: Option<Callback<()>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_select = on_select.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <LeptixNavigationMenuLink active=active on_select=on_select as_child=as_child node_ref=node_ref
            attr:data-slot="navigation-menu-link"
            attr:class=move || cn!("cn-navigation-menu-link", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixNavigationMenuLink>
    }
}

#[component]
pub fn NavigationMenuViewport(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <div class="cn-navigation-menu-viewport-wrapper absolute top-full left-0 flex justify-center">
            <LeptixNavigationMenuViewport as_child=as_child node_ref=node_ref
                attr:data-slot="navigation-menu-viewport"
                attr:class=move || cn!("cn-navigation-menu-viewport", &class.get().unwrap_or_default())
            />
        </div>
    }
}

#[component]
pub fn NavigationMenuIndicator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixNavigationMenuIndicator as_child=as_child node_ref=node_ref
            attr:data-slot="navigation-menu-indicator"
            attr:class=move || cn!("cn-navigation-menu-indicator", &class.get().unwrap_or_default())
        />
    }
}
