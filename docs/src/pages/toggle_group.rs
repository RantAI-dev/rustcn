use leptos::prelude::*;
use rustcn_ui::toggle_group::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn ToggleGroupPage() -> impl IntoView {
    view! {
        <PageHeader title="Toggle Group" description="A set of two-state buttons that can be toggled on or off." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <ToggleGroup r#type=ToggleGroupType::Multiple>
                <ToggleGroupItem value="bold">"Bold"</ToggleGroupItem>
                <ToggleGroupItem value="italic">"Italic"</ToggleGroupItem>
                <ToggleGroupItem value="underline">"Underline"</ToggleGroupItem>
            </ToggleGroup>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<ToggleGroup r#type=ToggleGroupType::Multiple>
    <ToggleGroupItem value="bold">"Bold"</ToggleGroupItem>
    <ToggleGroupItem value="italic">"Italic"</ToggleGroupItem>
    <ToggleGroupItem value="underline">"Underline"</ToggleGroupItem>
</ToggleGroup>"#;

const INSTALL_CODE: &str = "cargo add rustcn-toggle-group";

const USAGE_CODE: &str = r#"use rustcn_ui::toggle_group::*;

view! {
    <ToggleGroup r#type=ToggleGroupType::Multiple>
        <ToggleGroupItem value="bold">"Bold"</ToggleGroupItem>
        <ToggleGroupItem value="italic">"Italic"</ToggleGroupItem>
        <ToggleGroupItem value="underline">"Underline"</ToggleGroupItem>
    </ToggleGroup>
}"#;
