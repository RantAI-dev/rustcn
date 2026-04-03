use leptos::prelude::*;
use rustcn_ui::toggle::Toggle;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn TogglePage() -> impl IntoView {
    view! {
        <PageHeader title="Toggle" description="A two-state button that can be either on or off." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Toggle>"Bold"</Toggle>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Toggle>"Bold"</Toggle>"#;

const INSTALL_CODE: &str = "cargo add rustcn-toggle";

const USAGE_CODE: &str = r#"use rustcn_ui::toggle::Toggle;

view! { <Toggle>"Bold"</Toggle> }"#;
