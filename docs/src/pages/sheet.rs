use leptos::prelude::*;
use rustcn_ui::sheet::*;
use rustcn_ui::button::Button;
use rustcn_ui::label::Label;
use rustcn_ui::input::Input;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn SheetPage() -> impl IntoView {
    view! {
        <PageHeader title="Sheet" description="Extends the Dialog component to display content that complements the main content of the screen." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Sheet>
                <SheetTrigger>
                    <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Open Sheet"</Button>
                </SheetTrigger>
                <SheetContent>
                    <SheetHeader>
                        <SheetTitle>"Edit profile"</SheetTitle>
                        <SheetDescription>"Make changes to your profile here. Click save when you're done."</SheetDescription>
                    </SheetHeader>
                    <div class="grid gap-4 py-4">
                        <div class="grid grid-cols-4 items-center gap-4">
                            <Label class="text-right">"Name"</Label>
                            <Input class="col-span-3" value="Pedro Duarte" />
                        </div>
                        <div class="grid grid-cols-4 items-center gap-4">
                            <Label class="text-right">"Username"</Label>
                            <Input class="col-span-3" value="@peduarte" />
                        </div>
                    </div>
                    <SheetFooter>
                        <SheetClose>
                            <Button>"Save changes"</Button>
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Sheet>
    <SheetTrigger><Button>"Open Sheet"</Button></SheetTrigger>
    <SheetContent>
        <SheetHeader>
            <SheetTitle>"Edit profile"</SheetTitle>
            <SheetDescription>"Make changes to your profile."</SheetDescription>
        </SheetHeader>
        <SheetFooter>
            <SheetClose><Button>"Save"</Button></SheetClose>
        </SheetFooter>
    </SheetContent>
</Sheet>"#;

const INSTALL_CODE: &str = "cargo add rustcn-sheet rustcn-button";

const USAGE_CODE: &str = r#"use rustcn_ui::sheet::*;
use rustcn_ui::button::Button;

view! {
    <Sheet>
        <SheetTrigger><Button>"Open"</Button></SheetTrigger>
        <SheetContent>
            <SheetHeader>
                <SheetTitle>"Title"</SheetTitle>
                <SheetDescription>"Description"</SheetDescription>
            </SheetHeader>
            <SheetFooter>
                <SheetClose><Button>"Save"</Button></SheetClose>
            </SheetFooter>
        </SheetContent>
    </Sheet>
}"#;
