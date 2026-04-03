use leptos::prelude::*;
use rustcn_ui::separator::Separator;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn SeparatorPage() -> impl IntoView {
    view! {
        <PageHeader title="Separator" description="Visually or semantically separates content." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="width:100%;max-width:24rem">
                <div>
                    <h4 style="font-size:0.875rem;font-weight:500;margin:0">"RustCN"</h4>
                    <p style="font-size:0.875rem;color:hsl(var(--muted-foreground));margin:0.25rem 0">"An open-source UI component library."</p>
                </div>
                <Separator class="my-4".to_string() />
                <div style="display:flex;gap:1rem;font-size:0.875rem">
                    <span>"Docs"</span>
                    <Separator orientation=rustcn_ui::separator::Orientation::Vertical />
                    <span>"Source"</span>
                    <Separator orientation=rustcn_ui::separator::Orientation::Vertical />
                    <span>"Blog"</span>
                </div>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Separator />
<Separator orientation=Orientation::Vertical />"#;

const INSTALL_CODE: &str = "cargo add rustcn-separator";

const USAGE_CODE: &str = r#"use rustcn_ui::separator::Separator;

view! { <Separator /> }"#;
