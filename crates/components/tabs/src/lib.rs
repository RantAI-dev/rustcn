pub use leptix_tabs::ActivationMode;
use leptix_core::direction::Direction;
use leptix_tabs::{
    Tabs as LeptixTabs, TabsContent as LeptixTabsContent, TabsList as LeptixTabsList,
    TabsTrigger as LeptixTabsTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::*;

#[component]
pub fn Tabs(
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
        <LeptixTabs
            value=value
            default_value=default_value
            on_value_change=on_value_change
            orientation=orientation
            dir=dir
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="tabs"
            attr:class=move || cn!(
                "cn-tabs group/tabs flex data-[orientation=horizontal]:flex-col",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixTabs>
    }
}

#[derive(TwVariant)]
pub enum TabsListVariant {
    #[tw(default, class = "cn-tabs-list-variant-default bg-muted")]
    Default,
    #[tw(class = "cn-tabs-list-variant-line gap-1 bg-transparent")]
    Line,
}

#[derive(TwClass)]
#[tw(
    class = "cn-tabs-list group/tabs-list inline-flex w-fit items-center justify-center text-muted-foreground group-data-[orientation=vertical]/tabs:h-fit group-data-[orientation=vertical]/tabs:flex-col"
)]
pub struct TabsListClass {
    pub variant: TabsListVariant,
}

#[component]
pub fn TabsList(
    #[prop(into, optional)] variant: Option<TabsListVariant>,
    #[prop(into, optional)] r#loop: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    let variant = variant.unwrap_or_default();
    let list_class = TabsListClass { variant };

    let base_class = list_class.to_class();
    let variant_str = match variant {
        TabsListVariant::Default => "default",
        TabsListVariant::Line => "line",
    };

    view! {
        <LeptixTabsList
            r#loop=r#loop
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="tabs-list"
            attr:data-variant=variant_str
            attr:class=move || cn!(&base_class, &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixTabsList>
    }
}

#[component]
pub fn TabsTrigger(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixTabsTrigger
            value=value
            disabled=disabled
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="tabs-trigger"
            attr:class=move || cn!(
                "cn-tabs-trigger relative inline-flex h-[calc(100%-1px)] flex-1 items-center justify-center whitespace-nowrap text-foreground/60 transition-all hover:text-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 data-[state=active]:bg-background data-[state=active]:text-foreground",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixTabsTrigger>
    }
}

#[component]
pub fn TabsContent(
    #[prop(into)] value: String,
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixTabsContent
            value=value
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="tabs-content"
            attr:class=move || cn!("cn-tabs-content flex-1 outline-none", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixTabsContent>
    }
}
