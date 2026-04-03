use leptos::prelude::*;
use rustcn_ui::tooltip::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn TooltipPage() -> impl IntoView {
    view! {
        <PageHeader title="Tooltip" description="A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <TooltipProvider>
                <Tooltip>
                    <TooltipTrigger>
                        <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Hover me"</Button>
                    </TooltipTrigger>
                    <TooltipContent>
                        <p style="margin:0">"Add to library"</p>
                    </TooltipContent>
                </Tooltip>
            </TooltipProvider>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<TooltipProvider>
    <Tooltip>
        <TooltipTrigger>"Hover"</TooltipTrigger>
        <TooltipContent>"Tooltip text"</TooltipContent>
    </Tooltip>
</TooltipProvider>"#;

const INSTALL_CODE: &str = "cargo add rustcn-tooltip";

const USAGE_CODE: &str = r#"use rustcn_ui::tooltip::*;

view! {
    <TooltipProvider>
        <Tooltip>
            <TooltipTrigger>"Hover"</TooltipTrigger>
            <TooltipContent>"Tooltip text"</TooltipContent>
        </Tooltip>
    </TooltipProvider>
}"#;
