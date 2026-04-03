use leptos::prelude::*;
use rustcn_ui::dialog::*;
use rustcn_ui::button::Button;
use crate::CodeBlock;

#[component]
pub fn DialogPage() -> impl IntoView {
    view! {
        <h1>"Dialog"</h1>
        <p class="description">"A window overlaid on either the primary window or another dialog window, rendering the content underneath inert."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-dialog rustcn-button".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::dialog::*;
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
}"#.to_string() />
    }
}
