use leptos::prelude::*;
use rustcn_ui::tabs::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn TabsPage() -> impl IntoView {
    view! {
        <PageHeader title="Tabs" description="A set of layered sections of content — known as tab panels — that are displayed one at a time." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <div style="max-width:24rem;width:100%">
                <Tabs default_value="account".to_string()>
                    <TabsList>
                        <TabsTrigger value="account">"Account"</TabsTrigger>
                        <TabsTrigger value="password">"Password"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="account">
                        <p style="font-size:0.875rem;margin-top:0.5rem">"Make changes to your account here."</p>
                    </TabsContent>
                    <TabsContent value="password">
                        <p style="font-size:0.875rem;margin-top:0.5rem">"Change your password here."</p>
                    </TabsContent>
                </Tabs>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Tabs default_value="account".to_string()>
    <TabsList>
        <TabsTrigger value="account">"Account"</TabsTrigger>
        <TabsTrigger value="password">"Password"</TabsTrigger>
    </TabsList>
    <TabsContent value="account">"Account settings."</TabsContent>
    <TabsContent value="password">"Password settings."</TabsContent>
</Tabs>"#;

const INSTALL_CODE: &str = "cargo add rustcn-tabs";

const USAGE_CODE: &str = r#"use rustcn_ui::tabs::*;

view! {
    <Tabs default_value="account".to_string()>
        <TabsList>
            <TabsTrigger value="account">"Account"</TabsTrigger>
            <TabsTrigger value="password">"Password"</TabsTrigger>
        </TabsList>
        <TabsContent value="account">"Account settings."</TabsContent>
        <TabsContent value="password">"Password settings."</TabsContent>
    </Tabs>
}"#;
