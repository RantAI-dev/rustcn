use leptos::prelude::*;
use rustcn_ui::switch::Switch;
use rustcn_ui::label::Label;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn SwitchPage() -> impl IntoView {
    view! {
        <PageHeader title="Switch" description="A control that allows the user to toggle between on and off." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;align-items:center;gap:0.5rem">
                <Switch />
                <Label>"Airplane Mode"</Label>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Switch />
<Label>"Airplane Mode"</Label>"#;

const INSTALL_CODE: &str = "cargo add rustcn-switch";

const USAGE_CODE: &str = r#"use rustcn_ui::switch::Switch;

view! { <Switch /> }"#;
