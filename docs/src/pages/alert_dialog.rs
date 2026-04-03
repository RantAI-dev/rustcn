use leptos::prelude::*;
use rustcn_ui::alert_dialog::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn AlertDialogPage() -> impl IntoView {
    view! {
        <PageHeader title="Alert Dialog" description="A modal dialog that interrupts the user with important content and expects a response." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <AlertDialog>
                <AlertDialogTrigger>
                    <Button>"Open Alert Dialog"</Button>
                </AlertDialogTrigger>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
                        <AlertDialogDescription>"This action cannot be undone. This will permanently delete your account and remove your data from our servers."</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>
                            <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Cancel"</Button>
                        </AlertDialogCancel>
                        <AlertDialogAction>
                            <Button>"Continue"</Button>
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<AlertDialog>
    <AlertDialogTrigger><Button>"Open"</Button></AlertDialogTrigger>
    <AlertDialogContent>
        <AlertDialogHeader>
            <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
            <AlertDialogDescription>"This action cannot be undone."</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
            <AlertDialogCancel><Button variant=Outline>"Cancel"</Button></AlertDialogCancel>
            <AlertDialogAction><Button>"Continue"</Button></AlertDialogAction>
        </AlertDialogFooter>
    </AlertDialogContent>
</AlertDialog>"#;

const INSTALL_CODE: &str = "cargo add rustcn-alert-dialog rustcn-button";

const USAGE_CODE: &str = r#"use rustcn_ui::alert_dialog::*;
use rustcn_ui::button::Button;

view! {
    <AlertDialog>
        <AlertDialogTrigger><Button>"Open"</Button></AlertDialogTrigger>
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>"Title"</AlertDialogTitle>
                <AlertDialogDescription>"Description"</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel><Button>"Cancel"</Button></AlertDialogCancel>
                <AlertDialogAction><Button>"Continue"</Button></AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
}"#;
