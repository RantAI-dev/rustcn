use leptos::prelude::*;
use rustcn_ui::accordion::*;
use crate::CodeBlock;

#[component]
pub fn AccordionPage() -> impl IntoView {
    view! {
        <h1>"Accordion"</h1>
        <p class="description">"A vertically stacked set of interactive headings that each reveal an associated section of content."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-accordion".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::accordion::*;

view! {
    <Accordion r#type=AccordionType::Single collapsible=true>
        <AccordionItem value="item-1">
            <AccordionTrigger>"Is it accessible?"</AccordionTrigger>
            <AccordionContent>"Yes."</AccordionContent>
        </AccordionItem>
    </Accordion>
}"#.to_string() />
    }
}
