use leptos::prelude::*;
use rustcn_ui::skeleton::Skeleton;
use crate::CodeBlock;

#[component]
pub fn SkeletonPage() -> impl IntoView {
    view! {
        <h1>"Skeleton"</h1>
        <p class="description">"Use to show a placeholder while content is loading."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="display:flex;align-items:center;gap:1rem">
                <Skeleton class="h-12 w-12 rounded-full".to_string() />
                <div style="display:flex;flex-direction:column;gap:0.5rem">
                    <Skeleton class="h-4 w-[250px]".to_string() />
                    <Skeleton class="h-4 w-[200px]".to_string() />
                </div>
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-skeleton".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::skeleton::Skeleton;

view! {
    <Skeleton class="h-4 w-[250px]".to_string() />
}"#.to_string() />
    }
}
