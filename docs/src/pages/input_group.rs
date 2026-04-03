use leptos::prelude::*;
use rustcn_ui::input::Input;
use rustcn_ui::input_group::{InputGroup, InputGroupAddon, InputGroupText};
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn InputGroupPage() -> impl IntoView {
    view! {
        <PageHeader title="Input Group" description="Groups an input with addons and buttons." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <InputGroup>
                    <InputGroupAddon>
                        <InputGroupText>"@"</InputGroupText>
                    </InputGroupAddon>
                    <Input placeholder="Username".to_string() />
                </InputGroup>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<InputGroup>
    <InputGroupAddon>
        <InputGroupText>"@"</InputGroupText>
    </InputGroupAddon>
    <Input placeholder="Username".to_string() />
</InputGroup>"#;

const INSTALL_CODE: &str = "cargo add rustcn-input-group";

const USAGE_CODE: &str = r#"use rustcn_ui::input::Input;
use rustcn_ui::input_group::{InputGroup, InputGroupAddon, InputGroupText};

view! {
    <InputGroup>
        <InputGroupAddon>
            <InputGroupText>"@"</InputGroupText>
        </InputGroupAddon>
        <Input placeholder="Username".to_string() />
    </InputGroup>
}"#;
