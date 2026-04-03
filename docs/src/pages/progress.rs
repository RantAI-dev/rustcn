use leptos::prelude::*;
use rustcn_ui::progress::*;
use crate::CodeBlock;

#[component]
pub fn ProgressPage() -> impl IntoView {
    view! {
        <h1>"Progress"</h1>
        <p class="description">"Displays an indicator showing the completion progress of a task."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <div style="max-width:24rem;width:100%">
                <Progress value=60.0>
                    <ProgressTrack>
                        <ProgressIndicator />
                    </ProgressTrack>
                </Progress>
            </div>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-progress".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::progress::*;

view! {
    <Progress value=60.0>
        <ProgressTrack>
            <ProgressIndicator />
        </ProgressTrack>
    </Progress>
}"#.to_string() />
    }
}
