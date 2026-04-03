pub use leptix_progress::{ProgressIndicator as LeptixProgressIndicator, ProgressState};
use leptix_progress::Progress as LeptixProgress;
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Progress(
    #[prop(into, optional)] value: MaybeProp<f64>,
    #[prop(into, optional)] max: MaybeProp<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixProgress
            value=value
            max=max
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="progress"
            attr:class=move || cn!("cn-progress-root flex flex-wrap gap-3", &class.get().unwrap_or_default())
        >
            {children.with_value(|children| children())}
        </LeptixProgress>
    }
}

#[component]
pub fn ProgressTrack(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <div
            node_ref=node_ref
            data-slot="progress-track"
            class=move || cn!(
                "cn-progress-track relative flex w-full items-center overflow-x-hidden",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </div>
    }
}

#[component]
pub fn ProgressIndicator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixProgressIndicator
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="progress-indicator"
            attr:class=move || cn!("cn-progress-indicator h-full transition-all", &class.get().unwrap_or_default())
        />
    }
}
