use leptos::prelude::*;
use crate::layout::{PageHeader, CodeBlock};

#[component]
pub fn FormPage() -> impl IntoView {
    view! {
        <PageHeader
            title="Form"
            description="Building forms with validation."
        />

        <h2 id="overview">"Overview"</h2>
        <p>"Forms in rustcn use the leptix-form primitives to provide accessible, validated form fields."</p>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-form" lang="bash" />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE />
    }
}

const USAGE: &str = r#"use rustcn_ui::form::{FormField, FormLabel, FormControl, FormDescription, FormMessage};
use rustcn_ui::input::Input;

view! {
    <FormField name="email">
        <FormLabel>"Email"</FormLabel>
        <FormControl>
            <Input placeholder="email@example.com" />
        </FormControl>
        <FormDescription>"Enter your email address."</FormDescription>
        <FormMessage />
    </FormField>
}"#;
