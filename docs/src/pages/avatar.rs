use leptos::prelude::*;
use rustcn_ui::avatar::*;
use crate::CodeBlock;

#[component]
pub fn AvatarPage() -> impl IntoView {
    view! {
        <h1>"Avatar"</h1>
        <p class="description">"An image element with a fallback for representing the user."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-avatar".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::avatar::*;

view! {
    <Avatar>
        <AvatarImage src="https://example.com/avatar.png".to_string() />
        <AvatarFallback>"CN"</AvatarFallback>
    </Avatar>
}"#.to_string() />
    }
}
