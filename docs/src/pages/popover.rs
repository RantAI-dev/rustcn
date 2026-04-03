use leptos::prelude::*;
use rustcn_ui::popover::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn PopoverPage() -> impl IntoView {
    view! {
        <PageHeader title="Popover" description="Displays rich content in a portal, triggered by a button." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Popover>
                <PopoverTrigger>
                    <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Open popover"</Button>
                </PopoverTrigger>
                <PopoverContent>
                    <div style="display:grid;gap:0.5rem">
                        <h4 style="font-size:0.875rem;font-weight:500;margin:0">"Dimensions"</h4>
                        <p style="font-size:0.875rem;color:hsl(var(--muted-foreground));margin:0">"Set the dimensions for the layer."</p>
                    </div>
                </PopoverContent>
            </Popover>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Popover>
    <PopoverTrigger>"Open"</PopoverTrigger>
    <PopoverContent>"Content here"</PopoverContent>
</Popover>"#;

const INSTALL_CODE: &str = "cargo add rustcn-popover";

const USAGE_CODE: &str = r#"use rustcn_ui::popover::*;

view! {
    <Popover>
        <PopoverTrigger>"Open"</PopoverTrigger>
        <PopoverContent>"Content here"</PopoverContent>
    </Popover>
}"#;
