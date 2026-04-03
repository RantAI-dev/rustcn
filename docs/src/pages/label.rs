use leptos::prelude::*;
use rustcn_ui::label::Label;
use crate::CodeBlock;

#[component]
pub fn LabelPage() -> impl IntoView {
    view! {
        <h1>"Label"</h1>
        <p class="description">"Renders an accessible label associated with controls."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <Label>"Email address"</Label>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-label".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::label::Label;

view! { <Label>"Email"</Label> }"#.to_string() />
    }
}
