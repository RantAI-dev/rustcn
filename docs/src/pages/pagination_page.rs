use leptos::prelude::*;
use rustcn_ui::pagination::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn PaginationPageView() -> impl IntoView {
    view! {
        <PageHeader title="Pagination" description="Pagination with page navigation, next and previous links." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Pagination>
                <PaginationContent>
                    <PaginationItem>
                        <PaginationPrevious href="#".to_string() />
                    </PaginationItem>
                    <PaginationItem>
                        <PaginationLink href="#".to_string() is_active=true>"1"</PaginationLink>
                    </PaginationItem>
                    <PaginationItem>
                        <PaginationLink href="#".to_string()>"2"</PaginationLink>
                    </PaginationItem>
                    <PaginationItem>
                        <PaginationLink href="#".to_string()>"3"</PaginationLink>
                    </PaginationItem>
                    <PaginationItem>
                        <PaginationEllipsis />
                    </PaginationItem>
                    <PaginationItem>
                        <PaginationNext href="#".to_string() />
                    </PaginationItem>
                </PaginationContent>
            </Pagination>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r##"<Pagination>
    <PaginationContent>
        <PaginationItem>
            <PaginationPrevious href="#" />
        </PaginationItem>
        <PaginationItem>
            <PaginationLink href="#" is_active=true>"1"</PaginationLink>
        </PaginationItem>
        <PaginationItem>
            <PaginationLink href="#">"2"</PaginationLink>
        </PaginationItem>
        <PaginationItem>
            <PaginationLink href="#">"3"</PaginationLink>
        </PaginationItem>
        <PaginationItem>
            <PaginationEllipsis />
        </PaginationItem>
        <PaginationItem>
            <PaginationNext href="#" />
        </PaginationItem>
    </PaginationContent>
</Pagination>"##;

const INSTALL_CODE: &str = "cargo add rustcn-pagination";

const USAGE_CODE: &str = r##"use rustcn_ui::pagination::*;

view! {
    <Pagination>
        <PaginationContent>
            <PaginationItem>
                <PaginationPrevious href="#" />
            </PaginationItem>
            <PaginationItem>
                <PaginationLink href="#" is_active=true>"1"</PaginationLink>
            </PaginationItem>
            <PaginationItem>
                <PaginationLink href="#">"2"</PaginationLink>
            </PaginationItem>
            <PaginationItem>
                <PaginationNext href="#" />
            </PaginationItem>
        </PaginationContent>
    </Pagination>
}"##;
