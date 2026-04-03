use leptos::prelude::*;
use rustcn_ui::collapsible::{Collapsible, CollapsibleTrigger, CollapsibleContent};
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn CollapsiblePage() -> impl IntoView {
    view! {
        <PageHeader title="Collapsible" description="An interactive component which expands/collapses a panel." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <Collapsible>
                    <CollapsibleTrigger>
                        <button style="display:flex;align-items:center;gap:0.5rem;padding:0.5rem;font-weight:600">
                            "Toggle content"
                        </button>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <div style="padding:0.5rem;border:1px solid var(--border);border-radius:0.375rem;margin-top:0.25rem">
                            "This content can be expanded or collapsed."
                        </div>
                    </CollapsibleContent>
                </Collapsible>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Collapsible>
    <CollapsibleTrigger>
        <button>"Toggle content"</button>
    </CollapsibleTrigger>
    <CollapsibleContent>
        <div>"This content can be expanded or collapsed."</div>
    </CollapsibleContent>
</Collapsible>"#;

const INSTALL_CODE: &str = "cargo add rustcn-collapsible";

const USAGE_CODE: &str = r#"use rustcn_ui::collapsible::{Collapsible, CollapsibleTrigger, CollapsibleContent};

view! {
    <Collapsible>
        <CollapsibleTrigger>
            <button>"Toggle"</button>
        </CollapsibleTrigger>
        <CollapsibleContent>
            <p>"Hidden content revealed on toggle."</p>
        </CollapsibleContent>
    </Collapsible>
}"#;
