use leptos::prelude::*;
use rustcn_ui::aspect_ratio::AspectRatio;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn AspectRatioPage() -> impl IntoView {
    view! {
        <PageHeader title="Aspect Ratio" description="Displays content within a desired ratio." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:28rem;width:100%">
                <AspectRatio ratio=Signal::derive(|| 16.0 / 9.0)>
                    <img
                        src="https://images.unsplash.com/photo-1588345921523-c2dcdb7f1dcd?w=800&dpr=2&q=80"
                        alt="Photo by Drew Beamer"
                        style="width:100%;height:100%;object-fit:cover;border-radius:0.5rem"
                    />
                </AspectRatio>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<AspectRatio ratio=Signal::derive(|| 16.0 / 9.0)>
    <img
        src="https://images.unsplash.com/photo-1588345921523-c2dcdb7f1dcd?w=800&dpr=2&q=80"
        alt="Photo by Drew Beamer"
        style="width:100%;height:100%;object-fit:cover;border-radius:0.5rem"
    />
</AspectRatio>"#;

const INSTALL_CODE: &str = "cargo add rustcn-aspect-ratio";

const USAGE_CODE: &str = r#"use rustcn_ui::aspect_ratio::AspectRatio;

view! {
    <AspectRatio ratio=Signal::derive(|| 16.0 / 9.0)>
        <img src="..." alt="..." style="width:100%;height:100%;object-fit:cover" />
    </AspectRatio>
}"#;
