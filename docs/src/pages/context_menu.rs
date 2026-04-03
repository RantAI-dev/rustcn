use leptos::prelude::*;
use rustcn_ui::context_menu::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn ContextMenuPage() -> impl IntoView {
    view! {
        <PageHeader title="Context Menu" description="Displays a menu to the user \u{2014} such as a set of actions or functions \u{2014} triggered by a right click." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <ContextMenu>
                <ContextMenuTrigger>
                    <div class="flex h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed text-sm">
                        "Right click here"
                    </div>
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuItem>"Back" <ContextMenuShortcut>"\u{2318}["</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Forward" <ContextMenuShortcut>"\u{2318}]"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Reload" <ContextMenuShortcut>"\u{2318}R"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuSeparator />
                    <ContextMenuSub>
                        <ContextMenuSubTrigger>"More Tools"</ContextMenuSubTrigger>
                        <ContextMenuSubContent>
                            <ContextMenuItem>"Save Page As..." <ContextMenuShortcut>"\u{2318}S"</ContextMenuShortcut></ContextMenuItem>
                            <ContextMenuItem>"Create Shortcut..."</ContextMenuItem>
                            <ContextMenuItem>"Name Window..."</ContextMenuItem>
                            <ContextMenuSeparator />
                            <ContextMenuItem>"Developer Tools"</ContextMenuItem>
                        </ContextMenuSubContent>
                    </ContextMenuSub>
                    <ContextMenuSeparator />
                    <ContextMenuCheckboxItem checked=true>"Show Bookmarks Bar" <ContextMenuShortcut>"\u{2318}\u{21E7}B"</ContextMenuShortcut></ContextMenuCheckboxItem>
                    <ContextMenuCheckboxItem>"Show Full URLs"</ContextMenuCheckboxItem>
                    <ContextMenuSeparator />
                    <ContextMenuLabel>"People"</ContextMenuLabel>
                    <ContextMenuSeparator />
                    <ContextMenuItem>"Pedro Duarte"</ContextMenuItem>
                    <ContextMenuItem>"Colm Tuite"</ContextMenuItem>
                </ContextMenuContent>
            </ContextMenu>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<ContextMenu>
    <ContextMenuTrigger>
        <div class="flex h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed text-sm">
            "Right click here"
        </div>
    </ContextMenuTrigger>
    <ContextMenuContent>
        <ContextMenuItem>"Back"</ContextMenuItem>
        <ContextMenuItem>"Forward"</ContextMenuItem>
        <ContextMenuItem>"Reload"</ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuCheckboxItem checked=true>"Show Bookmarks"</ContextMenuCheckboxItem>
    </ContextMenuContent>
</ContextMenu>"#;

const INSTALL_CODE: &str = "cargo add rustcn-context-menu";

const USAGE_CODE: &str = r#"use rustcn_ui::context_menu::*;

view! {
    <ContextMenu>
        <ContextMenuTrigger>"Right click"</ContextMenuTrigger>
        <ContextMenuContent>
            <ContextMenuItem>"Item 1"</ContextMenuItem>
            <ContextMenuItem>"Item 2"</ContextMenuItem>
            <ContextMenuSeparator />
            <ContextMenuCheckboxItem checked=true>"Checked"</ContextMenuCheckboxItem>
        </ContextMenuContent>
    </ContextMenu>
}"#;
