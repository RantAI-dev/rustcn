use leptos::prelude::*;
use rustcn_ui::switch::Switch;
use rustcn_ui::label::Label;
use crate::CodeBlock;

#[component]
pub fn SwitchPage() -> impl IntoView {
    view! {
        <h1>"Switch"</h1>
        <p class="description">"A control that allows the user to toggle between on and off."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="display:flex;align-items:center;gap:0.5rem">
                <Switch />
                <Label>"Airplane Mode"</Label>
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-switch".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::switch::Switch;

view! { <Switch /> }"#.to_string() />
    }
}
