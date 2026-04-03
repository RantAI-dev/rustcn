use leptos::prelude::*;
use rustcn_ui::button::{Button, ButtonVariant, ButtonSize};
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn ButtonPage() -> impl IntoView {
    view! {
        <PageHeader title="Button" description="Displays a button or a component that looks like a button." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;gap:0.5rem;flex-wrap:wrap;align-items:center">
                <Button>"Default"</Button>
                <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
                <Button variant=ButtonVariant::Outline>"Outline"</Button>
                <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
                <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
                <Button variant=ButtonVariant::Link>"Link"</Button>
            </div>
        </ComponentPreview>

        <h2 id="sizes">"Sizes"</h2>
        <ComponentPreview code=SIZES_CODE>
            <div style="display:flex;gap:0.5rem;flex-wrap:wrap;align-items:center">
                <Button size=ButtonSize::Xs>"Extra Small"</Button>
                <Button size=ButtonSize::Sm>"Small"</Button>
                <Button size=ButtonSize::Default>"Default"</Button>
                <Button size=ButtonSize::Lg>"Large"</Button>
                <Button size=ButtonSize::Icon>"*"</Button>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Button>"Default"</Button>
<Button variant=ButtonVariant::Secondary>"Secondary"</Button>
<Button variant=ButtonVariant::Outline>"Outline"</Button>
<Button variant=ButtonVariant::Ghost>"Ghost"</Button>
<Button variant=ButtonVariant::Destructive>"Destructive"</Button>
<Button variant=ButtonVariant::Link>"Link"</Button>"#;

const SIZES_CODE: &str = r#"<Button size=ButtonSize::Xs>"Extra Small"</Button>
<Button size=ButtonSize::Sm>"Small"</Button>
<Button size=ButtonSize::Default>"Default"</Button>
<Button size=ButtonSize::Lg>"Large"</Button>
<Button size=ButtonSize::Icon>"*"</Button>"#;

const INSTALL_CODE: &str = "cargo add rustcn-button";

const USAGE_CODE: &str = r#"use rustcn_ui::button::{Button, ButtonVariant, ButtonSize};

view! {
    <Button variant=ButtonVariant::Default>"Click me"</Button>
    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Small"</Button>
    <Button variant=ButtonVariant::Destructive>"Delete"</Button>
}"#;
