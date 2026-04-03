use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Table(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <div data-slot="table-container" class="cn-table-container relative w-full overflow-x-auto">
            <table node_ref=node_ref data-slot="table"
                class=move || cn!("cn-table w-full caption-bottom text-sm", &class.get().unwrap_or_default())
            >
                {children.with_value(|children| children())}
            </table>
        </div>
    }
}

#[component]
pub fn TableHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <thead node_ref=node_ref data-slot="table-header"
            class=move || cn!("cn-table-header [&_tr]:border-b", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </thead>
    }
}

#[component]
pub fn TableBody(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <tbody node_ref=node_ref data-slot="table-body"
            class=move || cn!("cn-table-body [&_tr:last-child]:border-0", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </tbody>
    }
}

#[component]
pub fn TableFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <tfoot node_ref=node_ref data-slot="table-footer"
            class=move || cn!("cn-table-footer border-t font-medium [&>tr]:last:border-b-0", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </tfoot>
    }
}

#[component]
pub fn TableRow(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <tr node_ref=node_ref data-slot="table-row"
            class=move || cn!("cn-table-row has-aria-expanded:bg-muted/50 border-b transition-colors", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </tr>
    }
}

#[component]
pub fn TableHead(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <th node_ref=node_ref data-slot="table-head"
            class=move || cn!("cn-table-head text-muted-foreground h-10 px-2 text-left align-middle font-medium [&:has([role=checkbox])]:pr-0 [&>[role=checkbox]]:translate-y-[2px]", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </th>
    }
}

#[component]
pub fn TableCell(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <td node_ref=node_ref data-slot="table-cell"
            class=move || cn!("cn-table-cell p-2 align-middle [&:has([role=checkbox])]:pr-0 [&>[role=checkbox]]:translate-y-[2px]", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </td>
    }
}

#[component]
pub fn TableCaption(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    view! {
        <caption node_ref=node_ref data-slot="table-caption"
            class=move || cn!("cn-table-caption text-muted-foreground mt-4 text-sm", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </caption>
    }
}
