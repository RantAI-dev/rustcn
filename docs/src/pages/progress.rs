use leptos::prelude::*;
use rustcn_ui::progress::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn ProgressPage() -> impl IntoView {
    view! {
        <PageHeader title="Progress" description="Displays an indicator showing the completion progress of a task." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <Progress value=60.0>
                    <ProgressTrack>
                        <ProgressIndicator />
                    </ProgressTrack>
                </Progress>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Progress value=60.0>
    <ProgressTrack>
        <ProgressIndicator />
    </ProgressTrack>
</Progress>"#;

const INSTALL_CODE: &str = "cargo add rustcn-progress";

const USAGE_CODE: &str = r#"use rustcn_ui::progress::*;

view! {
    <Progress value=60.0>
        <ProgressTrack>
            <ProgressIndicator />
        </ProgressTrack>
    </Progress>
}"#;
