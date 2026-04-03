use leptos::prelude::*;
use rustcn_ui::visually_hidden::VisuallyHidden;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn VisuallyHiddenPage() -> impl IntoView {
    view! {
        <PageHeader title="Visually Hidden" description="Hides content visually while keeping it accessible to screen readers." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Button>
                "Close"
                <VisuallyHidden>"dialog"</VisuallyHidden>
            </Button>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Button>
    "Close"
    <VisuallyHidden>"dialog"</VisuallyHidden>
</Button>"#;

const INSTALL_CODE: &str = "cargo add rustcn-visually-hidden";

const USAGE_CODE: &str = r#"use rustcn_ui::visually_hidden::VisuallyHidden;
use rustcn_ui::button::Button;

view! {
    <Button>
        "Close"
        <VisuallyHidden>"dialog"</VisuallyHidden>
    </Button>
}"#;
