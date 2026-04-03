use leptos::prelude::*;
use rustcn_ui::menubar::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn MenubarPage() -> impl IntoView {
    view! {
        <PageHeader title="Menubar" description="A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Menubar>
                <MenubarMenu>
                    <MenubarTrigger>"File"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>"New Tab" <MenubarShortcut>"\u{2318}T"</MenubarShortcut></MenubarItem>
                        <MenubarItem>"New Window" <MenubarShortcut>"\u{2318}N"</MenubarShortcut></MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem>"Share"</MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem>"Print" <MenubarShortcut>"\u{2318}P"</MenubarShortcut></MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>"Edit"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>"Undo" <MenubarShortcut>"\u{2318}Z"</MenubarShortcut></MenubarItem>
                        <MenubarItem>"Redo" <MenubarShortcut>"\u{2318}\u{21E7}Z"</MenubarShortcut></MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem>"Cut" <MenubarShortcut>"\u{2318}X"</MenubarShortcut></MenubarItem>
                        <MenubarItem>"Copy" <MenubarShortcut>"\u{2318}C"</MenubarShortcut></MenubarItem>
                        <MenubarItem>"Paste" <MenubarShortcut>"\u{2318}V"</MenubarShortcut></MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>"View"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarCheckboxItem checked=true>"Always Show Bookmarks Bar"</MenubarCheckboxItem>
                        <MenubarCheckboxItem>"Always Show Full URLs"</MenubarCheckboxItem>
                        <MenubarSeparator />
                        <MenubarItem>"Reload" <MenubarShortcut>"\u{2318}R"</MenubarShortcut></MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem>"Toggle Fullscreen"</MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Menubar>
    <MenubarMenu>
        <MenubarTrigger>"File"</MenubarTrigger>
        <MenubarContent>
            <MenubarItem>"New Tab"</MenubarItem>
            <MenubarItem>"New Window"</MenubarItem>
            <MenubarSeparator />
            <MenubarItem>"Print"</MenubarItem>
        </MenubarContent>
    </MenubarMenu>
    <MenubarMenu>
        <MenubarTrigger>"Edit"</MenubarTrigger>
        <MenubarContent>
            <MenubarItem>"Undo"</MenubarItem>
            <MenubarItem>"Redo"</MenubarItem>
        </MenubarContent>
    </MenubarMenu>
</Menubar>"#;

const INSTALL_CODE: &str = "cargo add rustcn-menubar";

const USAGE_CODE: &str = r#"use rustcn_ui::menubar::*;

view! {
    <Menubar>
        <MenubarMenu>
            <MenubarTrigger>"File"</MenubarTrigger>
            <MenubarContent>
                <MenubarItem>"New Tab"</MenubarItem>
                <MenubarItem>"New Window"</MenubarItem>
                <MenubarSeparator />
                <MenubarItem>"Print"</MenubarItem>
            </MenubarContent>
        </MenubarMenu>
    </Menubar>
}"#;
