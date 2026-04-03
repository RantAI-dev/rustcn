use leptos::prelude::*;
use rustcn_ui::navigation_menu::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn NavigationMenuPage() -> impl IntoView {
    view! {
        <PageHeader title="Navigation Menu" description="A collection of links for navigating websites." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <NavigationMenu>
                <NavigationMenuList>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Getting Started"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <div class="grid gap-3 p-4 w-[400px]">
                                <NavigationMenuLink>
                                    <div class="text-sm font-medium leading-none">"Introduction"</div>
                                    <p class="text-sm leading-snug text-muted-foreground">"Re-usable components built with Leptos and Leptix."</p>
                                </NavigationMenuLink>
                                <NavigationMenuLink>
                                    <div class="text-sm font-medium leading-none">"Installation"</div>
                                    <p class="text-sm leading-snug text-muted-foreground">"How to install dependencies and structure your app."</p>
                                </NavigationMenuLink>
                            </div>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Components"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <div class="grid gap-3 p-4 w-[400px]">
                                <NavigationMenuLink>
                                    <div class="text-sm font-medium leading-none">"Alert Dialog"</div>
                                    <p class="text-sm leading-snug text-muted-foreground">"A modal dialog that interrupts the user."</p>
                                </NavigationMenuLink>
                                <NavigationMenuLink>
                                    <div class="text-sm font-medium leading-none">"Hover Card"</div>
                                    <p class="text-sm leading-snug text-muted-foreground">"For sighted users to preview content behind a link."</p>
                                </NavigationMenuLink>
                            </div>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuLink>"Documentation"</NavigationMenuLink>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<NavigationMenu>
    <NavigationMenuList>
        <NavigationMenuItem>
            <NavigationMenuTrigger>"Getting Started"</NavigationMenuTrigger>
            <NavigationMenuContent>
                <NavigationMenuLink>"Introduction"</NavigationMenuLink>
                <NavigationMenuLink>"Installation"</NavigationMenuLink>
            </NavigationMenuContent>
        </NavigationMenuItem>
        <NavigationMenuItem>
            <NavigationMenuLink>"Documentation"</NavigationMenuLink>
        </NavigationMenuItem>
    </NavigationMenuList>
</NavigationMenu>"#;

const INSTALL_CODE: &str = "cargo add rustcn-navigation-menu";

const USAGE_CODE: &str = r#"use rustcn_ui::navigation_menu::*;

view! {
    <NavigationMenu>
        <NavigationMenuList>
            <NavigationMenuItem>
                <NavigationMenuTrigger>"Menu"</NavigationMenuTrigger>
                <NavigationMenuContent>
                    <NavigationMenuLink>"Link 1"</NavigationMenuLink>
                    <NavigationMenuLink>"Link 2"</NavigationMenuLink>
                </NavigationMenuContent>
            </NavigationMenuItem>
        </NavigationMenuList>
    </NavigationMenu>
}"#;
