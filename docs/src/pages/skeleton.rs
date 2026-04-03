use leptos::prelude::*;
use rustcn_ui::skeleton::Skeleton;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn SkeletonPage() -> impl IntoView {
    view! {
        <PageHeader title="Skeleton" description="Use to show a placeholder while content is loading." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;align-items:center;gap:1rem">
                <Skeleton class="h-12 w-12 rounded-full".to_string() />
                <div style="display:flex;flex-direction:column;gap:0.5rem">
                    <Skeleton class="h-4 w-[250px]".to_string() />
                    <Skeleton class="h-4 w-[200px]".to_string() />
                </div>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Skeleton class="h-12 w-12 rounded-full".to_string() />
<Skeleton class="h-4 w-[250px]".to_string() />
<Skeleton class="h-4 w-[200px]".to_string() />"#;

const INSTALL_CODE: &str = "cargo add rustcn-skeleton";

const USAGE_CODE: &str = r#"use rustcn_ui::skeleton::Skeleton;

view! {
    <Skeleton class="h-4 w-[250px]".to_string() />
}"#;
