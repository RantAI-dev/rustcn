use leptos::prelude::*;
use rustcn_ui::dialog::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn DialogPage() -> impl IntoView {
    view! {
        <PageHeader title="Dialog" description="A window overlaid on either the primary window or another dialog window, rendering the content underneath inert." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Dialog>
                <DialogTrigger>
                    <Button>"Open Dialog"</Button>
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Are you sure?"</DialogTitle>
                        <DialogDescription>"This action cannot be undone."</DialogDescription>
                    </DialogHeader>
                    <DialogFooter>
                        <DialogClose>
                            <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Cancel"</Button>
                        </DialogClose>
                        <Button>"Continue"</Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Dialog>
    <DialogTrigger><Button>"Open"</Button></DialogTrigger>
    <DialogContent>
        <DialogHeader>
            <DialogTitle>"Are you sure?"</DialogTitle>
            <DialogDescription>"This action cannot be undone."</DialogDescription>
        </DialogHeader>
    </DialogContent>
</Dialog>"#;

const INSTALL_CODE: &str = "cargo add rustcn-dialog rustcn-button";

const USAGE_CODE: &str = r#"use rustcn_ui::dialog::*;
use rustcn_ui::button::Button;

view! {
    <Dialog>
        <DialogTrigger><Button>"Open"</Button></DialogTrigger>
        <DialogContent>
            <DialogHeader>
                <DialogTitle>"Title"</DialogTitle>
                <DialogDescription>"Description"</DialogDescription>
            </DialogHeader>
        </DialogContent>
    </Dialog>
}"#;
