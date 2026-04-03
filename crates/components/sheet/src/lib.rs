use leptix_dialog::{
    Dialog as LeptixDialog, DialogClose as LeptixDialogClose,
    DialogContent as LeptixDialogContent, DialogDescription as LeptixDialogDescription,
    DialogOverlay as LeptixDialogOverlay, DialogPortal as LeptixDialogPortal,
    DialogTitle as LeptixDialogTitle, DialogTrigger as LeptixDialogTrigger,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

impl SheetSide {
    fn as_str(&self) -> &'static str {
        match self {
            SheetSide::Top => "top",
            SheetSide::Right => "right",
            SheetSide::Bottom => "bottom",
            SheetSide::Left => "left",
        }
    }
}

#[component]
pub fn Sheet(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] default_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_open_change = on_open_change.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixDialog
            open=open
            default_open=default_open
            on_open_change=on_open_change
        >
            {children.with_value(|children| children())}
        </LeptixDialog>
    }
}

#[component]
pub fn SheetTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogTrigger
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="sheet-trigger"
            attr:class=move || class.get().unwrap_or_default()
        >
            {children.with_value(|children| children())}
        </LeptixDialogTrigger>
    }
}

#[component]
pub fn SheetClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogClose
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="sheet-close"
            attr:class=move || cn!("cn-sheet-close", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogClose>
    }
}

#[component]
pub fn SheetOverlay(
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixDialogOverlay
            force_mount=force_mount
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="sheet-overlay"
            attr:class=move || cn!("cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-[state=closed]:opacity-0 data-[state=open]:opacity-100", &class.get().unwrap_or_default())
        />
    }
}

#[component]
pub fn SheetContent(
    #[prop(into, optional)] side: Option<SheetSide>,
    #[prop(into, optional)] force_mount: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let side = side.unwrap_or_default();

    view! {
        <LeptixDialogPortal>
            <SheetOverlay />
            <LeptixDialogContent
                force_mount=force_mount
                as_child=as_child
                node_ref=node_ref
                attr:data-slot="sheet-content"
                attr:data-side=side.as_str()
                attr:class=move || cn!(
                    "cn-sheet-content data-[state=closed]:opacity-0 data-[state=open]:opacity-100 data-[side=bottom]:data-[state=closed]:translate-y-[2.5rem] data-[side=left]:data-[state=closed]:-translate-x-[2.5rem] data-[side=right]:data-[state=closed]:translate-x-[2.5rem] data-[side=top]:data-[state=closed]:-translate-y-[2.5rem]",
                    &class.get().unwrap_or_default()
                )
            >
                {children.with_value(|children| children())}
            </LeptixDialogContent>
        </LeptixDialogPortal>
    }
}

#[component]
pub fn SheetHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="sheet-header"
            class=move || cn!("cn-sheet-header flex flex-col", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn SheetFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="sheet-footer"
            class=move || cn!("cn-sheet-footer mt-auto flex flex-col", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn SheetTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogTitle
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="sheet-title"
            attr:class=move || cn!("cn-sheet-title cn-font-heading", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogTitle>
    }
}

#[component]
pub fn SheetDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixDialogDescription
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="sheet-description"
            attr:class=move || cn!("cn-sheet-description", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixDialogDescription>
    }
}
