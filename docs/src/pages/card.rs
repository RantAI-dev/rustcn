use leptos::prelude::*;
use rustcn_ui::card::*;
use crate::CodeBlock;

#[component]
pub fn CardPage() -> impl IntoView {
    view! {
        <h1>"Card"</h1>
        <p class="description">"Displays a card with header, content, and footer."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-card".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::card::*;

view! {
    <Card>
        <CardHeader>
            <CardTitle>"Project"</CardTitle>
            <CardDescription>"Deploy your new project."</CardDescription>
        </CardHeader>
        <CardContent>"Content"</CardContent>
        <CardFooter>"Footer"</CardFooter>
    </Card>
}"#.to_string() />
    }
}
