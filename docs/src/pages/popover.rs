use leptos::prelude::*;
use rustcn_ui::popover::*;
use rustcn_ui::button::Button;
use crate::CodeBlock;

#[component]
pub fn PopoverPage() -> impl IntoView {
    view! {
        <h1>"Popover"</h1>
        <p class="description">"Displays rich content in a portal, triggered by a button."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-popover".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::popover::*;

view! {
    <Popover>
        <PopoverTrigger>"Open"</PopoverTrigger>
        <PopoverContent>"Content here"</PopoverContent>
    </Popover>
}"#.to_string() />
    }
}
