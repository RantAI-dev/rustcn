use leptos::prelude::*;
use rustcn_ui::toggle::Toggle;
use crate::CodeBlock;

#[component]
pub fn TogglePage() -> impl IntoView {
    view! {
        <h1>"Toggle"</h1>
        <p class="description">"A two-state button that can be either on or off."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <Toggle>"Bold"</Toggle>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-toggle".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::toggle::Toggle;

view! { <Toggle>"Bold"</Toggle> }"#.to_string() />
    }
}
