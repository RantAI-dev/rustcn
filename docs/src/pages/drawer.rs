use leptos::prelude::*;
use rustcn_ui::drawer::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn DrawerPage() -> impl IntoView {
    view! {
        <PageHeader title="Drawer" description="A drawer component for mobile-friendly panels." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Drawer>
                <DrawerTrigger>
                    <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Open Drawer"</Button>
                </DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Edit profile"</DrawerTitle>
                        <DrawerDescription>"Make changes to your profile here. Click save when you're done."</DrawerDescription>
                    </DrawerHeader>
                    <div class="p-4">
                        <p>"Drawer body content goes here."</p>
                    </div>
                    <DrawerFooter>
                        <Button>"Save changes"</Button>
                        <DrawerClose>
                            <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Cancel"</Button>
                        </DrawerClose>
                    </DrawerFooter>
                </DrawerContent>
            </Drawer>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Drawer>
    <DrawerTrigger><Button>"Open Drawer"</Button></DrawerTrigger>
    <DrawerContent>
        <DrawerHeader>
            <DrawerTitle>"Edit profile"</DrawerTitle>
            <DrawerDescription>"Make changes to your profile."</DrawerDescription>
        </DrawerHeader>
        <DrawerFooter>
            <Button>"Save"</Button>
            <DrawerClose><Button variant=Outline>"Cancel"</Button></DrawerClose>
        </DrawerFooter>
    </DrawerContent>
</Drawer>"#;

const INSTALL_CODE: &str = "cargo add rustcn-drawer rustcn-button";

const USAGE_CODE: &str = r#"use rustcn_ui::drawer::*;
use rustcn_ui::button::Button;

view! {
    <Drawer>
        <DrawerTrigger><Button>"Open"</Button></DrawerTrigger>
        <DrawerContent>
            <DrawerHeader>
                <DrawerTitle>"Title"</DrawerTitle>
                <DrawerDescription>"Description"</DrawerDescription>
            </DrawerHeader>
            <DrawerFooter>
                <Button>"Submit"</Button>
                <DrawerClose><Button>"Cancel"</Button></DrawerClose>
            </DrawerFooter>
        </DrawerContent>
    </Drawer>
}"#;
