use leptos::prelude::*;
use rustcn_ui::accordion::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn AccordionPage() -> impl IntoView {
    view! {
        <PageHeader title="Accordion" description="A vertically stacked set of interactive headings that each reveal an associated section of content." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:28rem;width:100%">
                <Accordion r#type=AccordionType::Single collapsible=true default_value=vec!["item-1".to_string()]>
                    <AccordionItem value="item-1">
                        <AccordionTrigger>"Is it accessible?"</AccordionTrigger>
                        <AccordionContent>"Yes. It adheres to the WAI-ARIA design pattern."</AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="item-2">
                        <AccordionTrigger>"Is it styled?"</AccordionTrigger>
                        <AccordionContent>"Yes. It comes with default styles via the Nova theme that matches shadcn/ui."</AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="item-3">
                        <AccordionTrigger>"Is it animated?"</AccordionTrigger>
                        <AccordionContent>"Yes. It uses CSS animations for smooth open/close transitions."</AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Accordion r#type=AccordionType::Single collapsible=true>
    <AccordionItem value="item-1">
        <AccordionTrigger>"Is it accessible?"</AccordionTrigger>
        <AccordionContent>"Yes."</AccordionContent>
    </AccordionItem>
</Accordion>"#;

const INSTALL_CODE: &str = "cargo add rustcn-accordion";

const USAGE_CODE: &str = r#"use rustcn_ui::accordion::*;

view! {
    <Accordion r#type=AccordionType::Single collapsible=true>
        <AccordionItem value="item-1">
            <AccordionTrigger>"Is it accessible?"</AccordionTrigger>
            <AccordionContent>"Yes."</AccordionContent>
        </AccordionItem>
    </Accordion>
}"#;
