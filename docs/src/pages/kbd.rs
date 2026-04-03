use leptos::prelude::*;
use rustcn_ui::kbd::Kbd;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn KbdPage() -> impl IntoView {
    view! {
        <PageHeader title="Kbd" description="Displays a keyboard shortcut." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;gap:1rem;align-items:center;flex-wrap:wrap">
                <span style="display:inline-flex;gap:0.25rem;align-items:center">
                    <Kbd>"Ctrl"</Kbd>
                    <span>"+"</span>
                    <Kbd>"K"</Kbd>
                </span>
                <span style="display:inline-flex;gap:0.25rem;align-items:center">
                    <Kbd>"Shift"</Kbd>
                    <span>"+"</span>
                    <Kbd>"Enter"</Kbd>
                </span>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Kbd>"Ctrl"</Kbd>
<span>"+"</span>
<Kbd>"K"</Kbd>"#;

const INSTALL_CODE: &str = "cargo add rustcn-kbd";

const USAGE_CODE: &str = r#"use rustcn_ui::kbd::Kbd;

view! {
    <Kbd>"Ctrl"</Kbd>
    <span>"+"</span>
    <Kbd>"K"</Kbd>
}"#;
