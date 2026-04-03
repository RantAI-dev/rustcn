use leptos::prelude::*;
use rustcn_ui::table::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn TablePage() -> impl IntoView {
    view! {
        <PageHeader title="Table" description="A responsive table component." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Invoice"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead>"Method"</TableHead>
                        <TableHead>"Amount"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell>"INV001"</TableCell>
                        <TableCell>"Paid"</TableCell>
                        <TableCell>"Credit Card"</TableCell>
                        <TableCell>"$250.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>"INV002"</TableCell>
                        <TableCell>"Pending"</TableCell>
                        <TableCell>"PayPal"</TableCell>
                        <TableCell>"$150.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>"INV003"</TableCell>
                        <TableCell>"Unpaid"</TableCell>
                        <TableCell>"Bank Transfer"</TableCell>
                        <TableCell>"$350.00"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<Table>
    <TableHeader>
        <TableRow><TableHead>"Name"</TableHead></TableRow>
    </TableHeader>
    <TableBody>
        <TableRow><TableCell>"Alice"</TableCell></TableRow>
    </TableBody>
</Table>"#;

const INSTALL_CODE: &str = "cargo add rustcn-table";

const USAGE_CODE: &str = r#"use rustcn_ui::table::*;

view! {
    <Table>
        <TableHeader>
            <TableRow><TableHead>"Name"</TableHead></TableRow>
        </TableHeader>
        <TableBody>
            <TableRow><TableCell>"Alice"</TableCell></TableRow>
        </TableBody>
    </Table>
}"#;
