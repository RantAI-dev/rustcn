use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::*;

#[derive(TwVariant)]
pub enum BadgeVariant {
    #[tw(default, class = "cn-badge-variant-default")]
    Default,
    #[tw(class = "cn-badge-variant-secondary")]
    Secondary,
    #[tw(class = "cn-badge-variant-destructive")]
    Destructive,
    #[tw(class = "cn-badge-variant-outline")]
    Outline,
    #[tw(class = "cn-badge-variant-ghost")]
    Ghost,
    #[tw(class = "cn-badge-variant-link")]
    Link,
}

#[derive(TwClass)]
#[tw(
    class = "cn-badge group/badge inline-flex w-fit shrink-0 items-center justify-center overflow-hidden whitespace-nowrap focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 [&>svg]:pointer-events-none"
)]
pub struct BadgeClass {
    pub variant: BadgeVariant,
}

#[component]
pub fn Badge(
    #[prop(into, optional)] variant: Option<BadgeVariant>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    let badge_class = BadgeClass {
        variant: variant.unwrap_or_default(),
    };

    let base_class = badge_class.to_class();

    view! {
        <span
            node_ref=node_ref
            data-slot="badge"
            class=move || cn!(&base_class, &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </span>
    }
}
