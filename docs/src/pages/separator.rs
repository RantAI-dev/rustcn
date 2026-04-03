use leptos::prelude::*;
use rustcn_ui::separator::Separator;
use crate::CodeBlock;

#[component]
pub fn SeparatorPage() -> impl IntoView {
    view! {
        <h1>"Separator"</h1>
        <p class="description">"Visually or semantically separates content."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-separator".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::separator::Separator;

view! { <Separator /> }"#.to_string() />
    }
}
