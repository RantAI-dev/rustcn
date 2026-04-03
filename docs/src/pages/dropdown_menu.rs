use leptos::prelude::*;
use rustcn_ui::dropdown_menu::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn DropdownMenuPage() -> impl IntoView {
    view! {
        <PageHeader title="Dropdown Menu" description="Displays a menu to the user \u{2014} such as a set of actions or functions \u{2014} triggered by a button." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button variant=rustcn_ui::button::ButtonVariant::Outline>"Open"</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile" <DropdownMenuShortcut>"\u{2318}P"</DropdownMenuShortcut></DropdownMenuItem>
                        <DropdownMenuItem>"Billing" <DropdownMenuShortcut>"\u{2318}B"</DropdownMenuShortcut></DropdownMenuItem>
                        <DropdownMenuItem>"Settings" <DropdownMenuShortcut>"\u{2318},"</DropdownMenuShortcut></DropdownMenuItem>
                        <DropdownMenuItem>"Keyboard shortcuts" <DropdownMenuShortcut>"\u{2318}K"</DropdownMenuShortcut></DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Team"</DropdownMenuItem>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>"Invite users"</DropdownMenuSubTrigger>
                            <DropdownMenuSubContent>
                                <DropdownMenuItem>"Email"</DropdownMenuItem>
                                <DropdownMenuItem>"Message"</DropdownMenuItem>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem>"More..."</DropdownMenuItem>
                            </DropdownMenuSubContent>
                        </DropdownMenuSub>
                        <DropdownMenuItem>"New Team" <DropdownMenuShortcut>"\u{2318}+T"</DropdownMenuShortcut></DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>"Log out" <DropdownMenuShortcut>"\u{2318}\u{21E7}Q"</DropdownMenuShortcut></DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<DropdownMenu>
    <DropdownMenuTrigger><Button>"Open"</Button></DropdownMenuTrigger>
    <DropdownMenuContent>
        <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
        <DropdownMenuSeparator />
        <DropdownMenuItem>"Profile"</DropdownMenuItem>
        <DropdownMenuItem>"Billing"</DropdownMenuItem>
        <DropdownMenuItem>"Settings"</DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem>"Log out"</DropdownMenuItem>
    </DropdownMenuContent>
</DropdownMenu>"#;

const INSTALL_CODE: &str = "cargo add rustcn-dropdown-menu rustcn-button";

const USAGE_CODE: &str = r#"use rustcn_ui::dropdown_menu::*;
use rustcn_ui::button::Button;

view! {
    <DropdownMenu>
        <DropdownMenuTrigger><Button>"Open"</Button></DropdownMenuTrigger>
        <DropdownMenuContent>
            <DropdownMenuLabel>"Actions"</DropdownMenuLabel>
            <DropdownMenuSeparator />
            <DropdownMenuItem>"Edit"</DropdownMenuItem>
            <DropdownMenuItem>"Delete"</DropdownMenuItem>
        </DropdownMenuContent>
    </DropdownMenu>
}"#;
