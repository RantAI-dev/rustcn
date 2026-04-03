use leptos::prelude::*;
use rustcn_ui::breadcrumb::{
    Breadcrumb, BreadcrumbList, BreadcrumbItem, BreadcrumbLink,
    BreadcrumbSeparator, BreadcrumbPage as BreadcrumbPageItem,
};
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

const HASH: &str = "#";

#[component]
pub fn BreadcrumbPage() -> impl IntoView {
    view! {
        <PageHeader title="Breadcrumb" description="Displays the path to the current resource using a hierarchy of links." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Breadcrumb>
                <BreadcrumbList>
                    <BreadcrumbItem>
                        <BreadcrumbLink href=HASH.to_string()>"Home"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator>
                        <span>"/"</span>
                    </BreadcrumbSeparator>
                    <BreadcrumbItem>
                        <BreadcrumbLink href=HASH.to_string()>"Components"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator>
                        <span>"/"</span>
                    </BreadcrumbSeparator>
                    <BreadcrumbItem>
                        <BreadcrumbPageItem>"Breadcrumb"</BreadcrumbPageItem>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Breadcrumb>
    <BreadcrumbList>
        <BreadcrumbItem>
            <BreadcrumbLink href="/".to_string()>"Home"</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator>
            <span>"/"</span>
        </BreadcrumbSeparator>
        <BreadcrumbItem>
            <BreadcrumbLink href="/components".to_string()>"Components"</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator>
            <span>"/"</span>
        </BreadcrumbSeparator>
        <BreadcrumbItem>
            <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
        </BreadcrumbItem>
    </BreadcrumbList>
</Breadcrumb>"#;

const INSTALL_CODE: &str = "cargo add rustcn-breadcrumb";

const USAGE_CODE: &str = r#"use rustcn_ui::breadcrumb::{Breadcrumb, BreadcrumbList, BreadcrumbItem, BreadcrumbLink, BreadcrumbSeparator, BreadcrumbPage};

view! {
    <Breadcrumb>
        <BreadcrumbList>
            <BreadcrumbItem>
                <BreadcrumbLink href="/".to_string()>"Home"</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator>
                <span>"/"</span>
            </BreadcrumbSeparator>
            <BreadcrumbItem>
                <BreadcrumbPage>"Current"</BreadcrumbPage>
            </BreadcrumbItem>
        </BreadcrumbList>
    </Breadcrumb>
}"#;
