use leptos::prelude::*;
use rustcn_ui::radio_group::*;
use rustcn_ui::label::Label;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn RadioGroupPage() -> impl IntoView {
    view! {
        <PageHeader
            title="Radio Group"
            description="A set of checkable buttons \u{2014} known as radio buttons \u{2014} where no more than one of the buttons can be checked at a time."
        />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <RadioGroup default_value="default">
                <div style="display:flex;align-items:center;gap:0.5rem">
                    <RadioGroupItem value="default">{()}</RadioGroupItem>
                    <Label>"Default"</Label>
                </div>
                <div style="display:flex;align-items:center;gap:0.5rem">
                    <RadioGroupItem value="comfortable">{()}</RadioGroupItem>
                    <Label>"Comfortable"</Label>
                </div>
                <div style="display:flex;align-items:center;gap:0.5rem">
                    <RadioGroupItem value="compact">{()}</RadioGroupItem>
                    <Label>"Compact"</Label>
                </div>
            </RadioGroup>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<RadioGroup default_value="default">
    <div style="display:flex;align-items:center;gap:0.5rem">
        <RadioGroupItem value="default" />
        <Label>"Default"</Label>
    </div>
    <div style="display:flex;align-items:center;gap:0.5rem">
        <RadioGroupItem value="comfortable" />
        <Label>"Comfortable"</Label>
    </div>
    <div style="display:flex;align-items:center;gap:0.5rem">
        <RadioGroupItem value="compact" />
        <Label>"Compact"</Label>
    </div>
</RadioGroup>"#;

const INSTALL_CODE: &str = "cargo add rustcn-radio-group";

const USAGE_CODE: &str = r#"use rustcn_ui::radio_group::*;

view! {
    <RadioGroup default_value="default">
        <RadioGroupItem value="default" />
        <RadioGroupItem value="comfortable" />
        <RadioGroupItem value="compact" />
    </RadioGroup>
}"#;
