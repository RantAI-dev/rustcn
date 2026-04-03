use leptos::prelude::*;
use rustcn_ui::alert::*;
use crate::CodeBlock;

#[component]
pub fn AlertPage() -> impl IntoView {
    view! {
        <h1>"Alert"</h1>
        <p class="description">"Displays a callout for important information."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box" style="flex-direction:column;gap:1rem;align-items:stretch">
            <Alert>
                <AlertTitle>"Heads up!"</AlertTitle>
                <AlertDescription>"You can add components to your app using the CLI."</AlertDescription>
            </Alert>
            <Alert variant=AlertVariant::Destructive>
                <AlertTitle>"Error"</AlertTitle>
                <AlertDescription>"Your session has expired. Please log in again."</AlertDescription>
            </Alert>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-alert".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::alert::*;

view! {
    <Alert>
        <AlertTitle>"Heads up!"</AlertTitle>
        <AlertDescription>"You can add components."</AlertDescription>
    </Alert>
}"#.to_string() />
    }
}
