use leptos::prelude::*;
use rustcn_ui::textarea::Textarea;
use crate::CodeBlock;

#[component]
pub fn TextareaPage() -> impl IntoView {
    view! {
        <h1>"Textarea"</h1>
        <p class="description">"Displays a form textarea."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="max-width:24rem;width:100%">
                <Textarea placeholder="Type your message here.".to_string() />
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-textarea".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::textarea::Textarea;

view! { <Textarea placeholder="Message".to_string() /> }"#.to_string() />
    }
}
