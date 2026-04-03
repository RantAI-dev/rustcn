use leptos::prelude::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn SelectPage() -> impl IntoView {
    view! {
        <PageHeader title="Select" description="Displays a list of options for the user to pick from — triggered by a button." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview>
            <p style="font-size:0.875rem;color:hsl(var(--muted-foreground))">"Interactive preview coming soon."</p>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const INSTALL_CODE: &str = "cargo add rustcn-select";

const USAGE_CODE: &str = r#"use rustcn_ui::select::*;

view! {
    <Select>
        <SelectTrigger>
            <SelectValue placeholder="Select a fruit".to_string() />
        </SelectTrigger>
        <SelectContent>
            <SelectItem value="apple">"Apple"</SelectItem>
            <SelectItem value="banana">"Banana"</SelectItem>
            <SelectItem value="cherry">"Cherry"</SelectItem>
        </SelectContent>
    </Select>
}"#;
