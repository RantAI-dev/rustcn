pub use leptix_avatar::ImageLoadingStatus;
use leptix_avatar::{
    Avatar as LeptixAvatar, AvatarFallback as LeptixAvatarFallback,
    AvatarImage as LeptixAvatarImage,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum AvatarSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl AvatarSize {
    fn as_str(&self) -> &'static str {
        match self {
            AvatarSize::Sm => "sm",
            AvatarSize::Default => "default",
            AvatarSize::Lg => "lg",
        }
    }
}

#[component]
pub fn Avatar(
    #[prop(into, optional)] size: Option<AvatarSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let size = size.unwrap_or_default();

    view! {
        <LeptixAvatar
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="avatar"
            attr:data-size=size.as_str()
            attr:class=move || cn!(
                "cn-avatar group/avatar relative flex shrink-0 select-none after:absolute after:inset-0 after:border after:border-border after:mix-blend-darken dark:after:mix-blend-lighten",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixAvatar>
    }
}

#[component]
pub fn AvatarImage(
    #[prop(into, optional)] src: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixAvatarImage
            src=src
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="avatar-image"
            attr:class=move || cn!(
                "cn-avatar-image aspect-square size-full object-cover",
                &class.get().unwrap_or_default()
            )
        />
    }
}

#[component]
pub fn AvatarFallback(
    #[prop(into, optional)] delay_ms: MaybeProp<i32>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: ChildrenFn,
) -> impl IntoView {
    let children = StoredValue::new(children);

    view! {
        <LeptixAvatarFallback
            delay_ms=delay_ms
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="avatar-fallback"
            attr:class=move || cn!(
                "cn-avatar-fallback flex size-full items-center justify-center text-sm group-data-[size=sm]/avatar:text-xs",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixAvatarFallback>
    }
}

#[component]
pub fn AvatarBadge(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <span
            node_ref=node_ref
            data-slot="avatar-badge"
            class=move || cn!(
                "cn-avatar-badge absolute right-0 bottom-0 z-10 inline-flex items-center justify-center rounded-full bg-blend-color ring-2 select-none",
                "group-data-[size=sm]/avatar:size-2 group-data-[size=sm]/avatar:[&>svg]:hidden",
                "group-data-[size=default]/avatar:size-2.5 group-data-[size=default]/avatar:[&>svg]:size-2",
                "group-data-[size=lg]/avatar:size-3 group-data-[size=lg]/avatar:[&>svg]:size-2",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </span>
    }
}

#[component]
pub fn AvatarGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="avatar-group"
            class=move || cn!(
                "cn-avatar-group group/avatar-group flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn AvatarGroupCount(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="avatar-group-count"
            class=move || cn!(
                "cn-avatar-group-count relative flex shrink-0 items-center justify-center ring-2 ring-background",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}
