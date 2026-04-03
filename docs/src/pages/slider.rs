use leptos::prelude::*;
use rustcn_ui::slider::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn SliderPage() -> impl IntoView {
    view! {
        <PageHeader title="Slider" description="An input where the user selects a value from within a given range." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <Slider default_value=vec![50.0]>
                    <SliderTrack>
                        <SliderRange />
                    </SliderTrack>
                    <SliderThumb />
                </Slider>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Slider default_value=vec![50.0]>
    <SliderTrack><SliderRange /></SliderTrack>
    <SliderThumb />
</Slider>"#;

const INSTALL_CODE: &str = "cargo add rustcn-slider";

const USAGE_CODE: &str = r#"use rustcn_ui::slider::*;

view! {
    <Slider default_value=vec![50.0]>
        <SliderTrack><SliderRange /></SliderTrack>
        <SliderThumb />
    </Slider>
}"#;
