use leptos::prelude::*;
use rustcn_ui::alert::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn AlertPage() -> impl IntoView {
    view! {
        <PageHeader title="Alert" description="Displays a callout for important information." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="display:flex;flex-direction:column;gap:1rem;align-items:stretch;width:100%">
                <Alert>
                    <AlertTitle>"Heads up!"</AlertTitle>
                    <AlertDescription>"You can add components to your app using the CLI."</AlertDescription>
                </Alert>
                <Alert variant=AlertVariant::Destructive>
                    <AlertTitle>"Error"</AlertTitle>
                    <AlertDescription>"Your session has expired. Please log in again."</AlertDescription>
                </Alert>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Alert>
    <AlertTitle>"Heads up!"</AlertTitle>
    <AlertDescription>"You can add components."</AlertDescription>
</Alert>
<Alert variant=AlertVariant::Destructive>
    <AlertTitle>"Error"</AlertTitle>
    <AlertDescription>"Your session has expired."</AlertDescription>
</Alert>"#;

const INSTALL_CODE: &str = "cargo add rustcn-alert";

const USAGE_CODE: &str = r#"use rustcn_ui::alert::*;

view! {
    <Alert>
        <AlertTitle>"Heads up!"</AlertTitle>
        <AlertDescription>"You can add components."</AlertDescription>
    </Alert>
}"#;
