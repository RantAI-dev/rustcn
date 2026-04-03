use leptos::prelude::*;
use rustcn_ui::password_toggle::{PasswordToggleField, PasswordToggleFieldInput, PasswordToggleFieldToggle};
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn PasswordTogglePage() -> impl IntoView {
    view! {
        <PageHeader title="Password Toggle" description="A button to toggle password visibility." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <PasswordToggleField>
                    <PasswordToggleFieldInput />
                    <PasswordToggleFieldToggle>"Show"</PasswordToggleFieldToggle>
                </PasswordToggleField>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<PasswordToggleField>
    <PasswordToggleFieldInput />
    <PasswordToggleFieldToggle>"Show"</PasswordToggleFieldToggle>
</PasswordToggleField>"#;

const INSTALL_CODE: &str = "cargo add rustcn-password-toggle";

const USAGE_CODE: &str = r#"use rustcn_ui::password_toggle::{PasswordToggleField, PasswordToggleFieldInput, PasswordToggleFieldToggle};

view! {
    <PasswordToggleField>
        <PasswordToggleFieldInput />
        <PasswordToggleFieldToggle>"Show"</PasswordToggleFieldToggle>
    </PasswordToggleField>
}"#;
