use leptos::prelude::*;
use rustcn_ui::checkbox::Checkbox;
use rustcn_ui::label::Label;
use crate::CodeBlock;

#[component]
pub fn CheckboxPage() -> impl IntoView {
    view! {
        <h1>"Checkbox"</h1>
        <p class="description">"A control that allows the user to toggle between checked and not checked."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="display:flex;align-items:center;gap:0.5rem">
                <Checkbox>{()}</Checkbox>
                <Label>"Accept terms and conditions"</Label>
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-checkbox".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::checkbox::Checkbox;

view! { <Checkbox /> }"#.to_string() />
    }
}
