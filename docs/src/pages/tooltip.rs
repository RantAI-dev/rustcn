use leptos::prelude::*;
use rustcn_ui::tooltip::*;
use rustcn_ui::button::Button;
use crate::CodeBlock;

#[component]
pub fn TooltipPage() -> impl IntoView {
    view! {
        <h1>"Tooltip"</h1>
        <p class="description">"A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-tooltip".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::tooltip::*;

view! {
    <TooltipProvider>
        <Tooltip>
            <TooltipTrigger>"Hover"</TooltipTrigger>
            <TooltipContent>"Tooltip text"</TooltipContent>
        </Tooltip>
    </TooltipProvider>
}"#.to_string() />
    }
}
