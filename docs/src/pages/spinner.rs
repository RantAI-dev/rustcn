use leptos::prelude::*;
use rustcn_ui::spinner::Spinner;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn SpinnerPage() -> impl IntoView {
    view! {
        <PageHeader title="Spinner" description="Displays a loading spinner animation." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;gap:1.5rem;align-items:center">
                <Spinner class="size-4" />
                <Spinner class="size-6" />
                <Spinner class="size-8" />
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Spinner class="size-4" />
<Spinner class="size-6" />
<Spinner class="size-8" />"#;

const INSTALL_CODE: &str = "cargo add rustcn-spinner";

const USAGE_CODE: &str = r#"use rustcn_ui::spinner::Spinner;

view! {
    <Spinner />
    <Spinner class="size-8" />
}"#;
