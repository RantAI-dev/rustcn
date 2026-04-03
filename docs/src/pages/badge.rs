use leptos::prelude::*;
use rustcn_ui::badge::{Badge, BadgeVariant};
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn BadgePage() -> impl IntoView {
    view! {
        <PageHeader title="Badge" description="Displays a badge or a component that looks like a badge." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;gap:0.5rem;flex-wrap:wrap">
                <Badge>"Default"</Badge>
                <Badge variant=BadgeVariant::Secondary>"Secondary"</Badge>
                <Badge variant=BadgeVariant::Outline>"Outline"</Badge>
                <Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Badge>"Default"</Badge>
<Badge variant=BadgeVariant::Secondary>"Secondary"</Badge>
<Badge variant=BadgeVariant::Outline>"Outline"</Badge>
<Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>"#;

const INSTALL_CODE: &str = "cargo add rustcn-badge";

const USAGE_CODE: &str = r#"use rustcn_ui::badge::{Badge, BadgeVariant};

view! {
    <Badge>"Default"</Badge>
    <Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>
}"#;
