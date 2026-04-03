use leptos::prelude::*;
use rustcn_ui::badge::{Badge, BadgeVariant};
use crate::CodeBlock;

#[component]
pub fn BadgePage() -> impl IntoView {
    view! {
        <h1>"Badge"</h1>
        <p class="description">"Displays a badge or a component that looks like a badge."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="display:flex;gap:0.5rem;flex-wrap:wrap">
                <Badge>"Default"</Badge>
                <Badge variant=BadgeVariant::Secondary>"Secondary"</Badge>
                <Badge variant=BadgeVariant::Outline>"Outline"</Badge>
                <Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-badge".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::badge::{Badge, BadgeVariant};

view! {
    <Badge>"Default"</Badge>
    <Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>
}"#.to_string() />
    }
}
