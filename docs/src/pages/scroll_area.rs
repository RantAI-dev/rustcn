use leptos::prelude::*;
use rustcn_ui::scroll_area::ScrollArea;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn ScrollAreaPage() -> impl IntoView {
    view! {
        <PageHeader title="Scroll Area" description="Augments native scroll functionality for custom, cross-browser styling." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <ScrollArea class="h-72 w-48 rounded-md border">
                <div class="p-4">
                    <h4 class="mb-4 text-sm font-medium leading-none">"Tags"</h4>
                    <div class="text-sm">"v1.0.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.1.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.2.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.3.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.4.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.5.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.6.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.7.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.8.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v1.9.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v2.0.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v2.1.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v2.2.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v2.3.0"</div>
                    <div class="my-2 h-px bg-border" />
                    <div class="text-sm">"v2.4.0"</div>
                </div>
            </ScrollArea>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<ScrollArea class="h-72 w-48 rounded-md border">
    <div class="p-4">
        <h4 class="mb-4 text-sm font-medium leading-none">"Tags"</h4>
        // ... list items
    </div>
</ScrollArea>"#;

const INSTALL_CODE: &str = "cargo add rustcn-scroll-area";

const USAGE_CODE: &str = r#"use rustcn_ui::scroll_area::ScrollArea;

view! {
    <ScrollArea class="h-72 w-48 rounded-md border">
        <div class="p-4">
            // scrollable content
        </div>
    </ScrollArea>
}"#;
