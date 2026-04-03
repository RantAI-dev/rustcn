use leptos::prelude::*;
use rustcn_ui::slider::*;
use crate::CodeBlock;

#[component]
pub fn SliderPage() -> impl IntoView {
    view! {
        <h1>"Slider"</h1>
        <p class="description">"An input where the user selects a value from within a given range."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="max-width:24rem;width:100%">
                <Slider default_value=vec![50.0]>
                    <SliderTrack>
                        <SliderRange />
                    </SliderTrack>
                    <SliderThumb />
                </Slider>
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-slider".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::slider::*;

view! {
    <Slider default_value=vec![50.0]>
        <SliderTrack><SliderRange /></SliderTrack>
        <SliderThumb />
    </Slider>
}"#.to_string() />
    }
}
