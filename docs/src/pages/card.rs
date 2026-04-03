use leptos::prelude::*;
use rustcn_ui::card::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn CardPage() -> impl IntoView {
    view! {
        <PageHeader title="Card" description="Displays a card with header, content, and footer." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Card>
                <CardHeader>
                    <CardTitle>"Card Title"</CardTitle>
                    <CardDescription>"Card description goes here."</CardDescription>
                </CardHeader>
                <CardContent>
                    <p style="margin:0">"Card content with any elements you need."</p>
                </CardContent>
                <CardFooter>
                    <p style="margin:0;font-size:0.875rem;color:hsl(var(--muted-foreground))">"Card footer"</p>
                </CardFooter>
            </Card>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Card>
    <CardHeader>
        <CardTitle>"Card Title"</CardTitle>
        <CardDescription>"Card description goes here."</CardDescription>
    </CardHeader>
    <CardContent>"Content"</CardContent>
    <CardFooter>"Footer"</CardFooter>
</Card>"#;

const INSTALL_CODE: &str = "cargo add rustcn-card";

const USAGE_CODE: &str = r#"use rustcn_ui::card::*;

view! {
    <Card>
        <CardHeader>
            <CardTitle>"Project"</CardTitle>
            <CardDescription>"Deploy your new project."</CardDescription>
        </CardHeader>
        <CardContent>"Content"</CardContent>
        <CardFooter>"Footer"</CardFooter>
    </Card>
}"#;
