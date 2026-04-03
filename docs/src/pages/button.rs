use leptos::prelude::*;
use rustcn_ui::button::{Button, ButtonVariant, ButtonSize};
use crate::CodeBlock;

#[component]
pub fn ButtonPage() -> impl IntoView {
    view! {
        <h1>"Button"</h1>
        <p class="description">"Displays a button or a component that looks like a button."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="display:flex;gap:0.5rem;flex-wrap:wrap;align-items:center">
                <Button>"Default"</Button>
                <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
                <Button variant=ButtonVariant::Outline>"Outline"</Button>
                <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
                <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
                <Button variant=ButtonVariant::Link>"Link"</Button>
            </div>
        </div>

        <h2 id="sizes">"Sizes"</h2>
        <div class="preview-box">
            <div style="display:flex;gap:0.5rem;flex-wrap:wrap;align-items:center">
                <Button size=ButtonSize::Xs>"Extra Small"</Button>
                <Button size=ButtonSize::Sm>"Small"</Button>
                <Button size=ButtonSize::Default>"Default"</Button>
                <Button size=ButtonSize::Lg>"Large"</Button>
                <Button size=ButtonSize::Icon>"*"</Button>
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-button".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::button::{Button, ButtonVariant, ButtonSize};

view! {
    <Button variant=ButtonVariant::Default>"Click me"</Button>
    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Small"</Button>
    <Button variant=ButtonVariant::Destructive>"Delete"</Button>
}"#.to_string() />
    }
}
