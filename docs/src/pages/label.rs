use leptos::prelude::*;
use rustcn_ui::label::Label;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn LabelPage() -> impl IntoView {
    view! {
        <PageHeader title="Label" description="Renders an accessible label associated with controls." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Label>"Email address"</Label>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Label>"Email address"</Label>"#;

const INSTALL_CODE: &str = "cargo add rustcn-label";

const USAGE_CODE: &str = r#"use rustcn_ui::label::Label;

view! { <Label>"Email"</Label> }"#;
