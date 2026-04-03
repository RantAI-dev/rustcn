use leptos::prelude::*;
use rustcn_ui::textarea::Textarea;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn TextareaPage() -> impl IntoView {
    view! {
        <PageHeader title="Textarea" description="Displays a form textarea." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <Textarea placeholder="Type your message here.".to_string() />
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Textarea placeholder="Type your message here.".to_string() />"#;

const INSTALL_CODE: &str = "cargo add rustcn-textarea";

const USAGE_CODE: &str = r#"use rustcn_ui::textarea::Textarea;

view! { <Textarea placeholder="Message".to_string() /> }"#;
