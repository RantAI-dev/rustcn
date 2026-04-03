use leptos::prelude::*;
use rustcn_ui::input::Input;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn InputPage() -> impl IntoView {
    view! {
        <PageHeader title="Input" description="Displays a form input field." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <Input placeholder="Email".to_string() />
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Input placeholder="Email".to_string() />"#;

const INSTALL_CODE: &str = "cargo add rustcn-input";

const USAGE_CODE: &str = r#"use rustcn_ui::input::Input;

view! {
    <Input r#type="email".to_string() placeholder="Email".to_string() />
}"#;
