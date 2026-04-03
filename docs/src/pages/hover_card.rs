use leptos::prelude::*;
use rustcn_ui::hover_card::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

const HASH: &str = "#";

#[component]
pub fn HoverCardPage() -> impl IntoView {
    view! {
        <PageHeader title="Hover Card" description="For sighted users to preview content available behind a link." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <HoverCard>
                <HoverCardTrigger>
                    <a href=HASH class="underline decoration-dotted underline-offset-4 font-medium">"rustcn"</a>
                </HoverCardTrigger>
                <HoverCardContent>
                    <div class="flex justify-between space-x-4">
                        <div class="space-y-1">
                            <h4 class="text-sm font-semibold">"rustcn"</h4>
                            <p class="text-sm">"The Rust component library. Built with Leptos and Leptix primitives."</p>
                            <div class="flex items-center pt-2">
                                <span class="text-xs text-muted-foreground">"Joined December 2024"</span>
                            </div>
                        </div>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r####"<HoverCard>
    <HoverCardTrigger>
        <a href="#">"rustcn"</a>
    </HoverCardTrigger>
    <HoverCardContent>
        <div class="space-y-1">
            <h4 class="text-sm font-semibold">"rustcn"</h4>
            <p class="text-sm">"The Rust component library."</p>
        </div>
    </HoverCardContent>
</HoverCard>"####;

const INSTALL_CODE: &str = "cargo add rustcn-hover-card";

const USAGE_CODE: &str = r#"use rustcn_ui::hover_card::*;

view! {
    <HoverCard>
        <HoverCardTrigger>"Hover me"</HoverCardTrigger>
        <HoverCardContent>
            <p>"Card content here"</p>
        </HoverCardContent>
    </HoverCard>
}"#;
