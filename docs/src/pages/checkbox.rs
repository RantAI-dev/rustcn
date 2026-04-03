use leptos::prelude::*;
use rustcn_ui::checkbox::Checkbox;
use rustcn_ui::label::Label;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn CheckboxPage() -> impl IntoView {
    view! {
        <PageHeader title="Checkbox" description="A control that allows the user to toggle between checked and not checked." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;align-items:center;gap:0.5rem">
                <Checkbox>{()}</Checkbox>
                <Label>"Accept terms and conditions"</Label>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Checkbox />
<Label>"Accept terms and conditions"</Label>"#;

const INSTALL_CODE: &str = "cargo add rustcn-checkbox";

const USAGE_CODE: &str = r#"use rustcn_ui::checkbox::Checkbox;

view! { <Checkbox /> }"#;
