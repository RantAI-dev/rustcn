use leptix_core::direction::Direction;
use leptix_slider::{
    Slider as LeptixSlider, SliderRange as LeptixSliderRange, SliderThumb as LeptixSliderThumb,
    SliderTrack as LeptixSliderTrack,
};
use leptos::prelude::*;
use leptos_node_ref::AnyNodeRef;
use rustcn_core::cn;

#[component]
pub fn Slider(
    #[prop(into, optional)] value: MaybeProp<Vec<f64>>,
    #[prop(into, optional)] default_value: MaybeProp<Vec<f64>>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<f64>>>,
    #[prop(into, optional)] on_value_commit: Option<Callback<Vec<f64>>>,
    #[prop(into, optional, default = 0.0.into())] min: MaybeProp<f64>,
    #[prop(into, optional, default = 100.0.into())] max: MaybeProp<f64>,
    #[prop(into, optional, default = 1.0.into())] step: MaybeProp<f64>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] orientation: MaybeProp<String>,
    #[prop(into, optional)] dir: MaybeProp<Direction>,
    #[prop(into, optional)] inverted: MaybeProp<bool>,
    #[prop(into, optional)] thumb_alignment: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());
    let on_value_change = on_value_change.unwrap_or_else(|| Callback::new(|_| {}));
    let on_value_commit = on_value_commit.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <LeptixSlider
            value=value
            default_value=default_value
            on_value_change=on_value_change
            on_value_commit=on_value_commit
            min=min
            max=max
            step=step
            disabled=disabled
            orientation=orientation
            dir=dir
            inverted=inverted
            thumb_alignment=thumb_alignment
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="slider"
            attr:class=move || cn!(
                "cn-slider relative flex w-full touch-none items-center select-none data-[orientation=horizontal]:h-5 data-[orientation=vertical]:h-full data-[orientation=vertical]:w-5 data-[orientation=vertical]:flex-col data-[disabled]:opacity-50",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixSlider>
    }
}

#[component]
pub fn SliderTrack(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
    children: TypedChildrenFn<impl IntoView + 'static>,
) -> impl IntoView {
    let children = StoredValue::new(children.into_inner());

    view! {
        <LeptixSliderTrack
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="slider-track"
            attr:class=move || cn!(
                "cn-slider-track relative grow overflow-hidden select-none",
                &class.get().unwrap_or_default()
            )
        >
            {children.with_value(|children| children())}
        </LeptixSliderTrack>
    }
}

#[component]
pub fn SliderRange(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixSliderRange
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="slider-range"
            attr:class=move || cn!(
                "cn-slider-range select-none data-[orientation=horizontal]:h-full data-[orientation=vertical]:w-full",
                &class.get().unwrap_or_default()
            )
        />
    }
}

#[component]
pub fn SliderThumb(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] as_child: MaybeProp<bool>,
    #[prop(into, optional)] node_ref: AnyNodeRef,
) -> impl IntoView {
    view! {
        <LeptixSliderThumb
            as_child=as_child
            node_ref=node_ref
            attr:data-slot="slider-thumb"
            attr:class=move || cn!(
                "cn-slider-thumb block shrink-0 select-none disabled:pointer-events-none disabled:opacity-50",
                &class.get().unwrap_or_default()
            )
        />
    }
}
