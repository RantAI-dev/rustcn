use leptos::prelude::*;
use rustcn_ui::input::Input;
use crate::CodeBlock;

#[component]
pub fn InputPage() -> impl IntoView {
    view! {
        <h1>"Input"</h1>
        <p class="description">"Displays a form input field."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="max-width:24rem;width:100%">
                <Input placeholder="Email".to_string() />
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-input".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::input::Input;

view! {
    <Input r#type="email".to_string() placeholder="Email".to_string() />
}"#.to_string() />
    }
}
