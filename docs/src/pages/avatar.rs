use leptos::prelude::*;
use rustcn_ui::avatar::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn AvatarPage() -> impl IntoView {
    view! {
        <PageHeader title="Avatar" description="An image element with a fallback for representing the user." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;gap:1rem;align-items:center">
                <Avatar>
                    <AvatarImage src="https://github.com/shadcn.png".to_string() />
                    <AvatarFallback>"CN"</AvatarFallback>
                </Avatar>
                <Avatar size=AvatarSize::Lg>
                    <AvatarFallback>"RN"</AvatarFallback>
                </Avatar>
                <Avatar size=AvatarSize::Sm>
                    <AvatarFallback>"SM"</AvatarFallback>
                </Avatar>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Avatar>
    <AvatarImage src="https://example.com/avatar.png".to_string() />
    <AvatarFallback>"CN"</AvatarFallback>
</Avatar>"#;

const INSTALL_CODE: &str = "cargo add rustcn-avatar";

const USAGE_CODE: &str = r#"use rustcn_ui::avatar::*;

view! {
    <Avatar>
        <AvatarImage src="https://example.com/avatar.png".to_string() />
        <AvatarFallback>"CN"</AvatarFallback>
    </Avatar>
}"#;
