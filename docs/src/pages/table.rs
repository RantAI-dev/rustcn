use leptos::prelude::*;
use rustcn_ui::table::*;
use crate::CodeBlock;

#[component]
pub fn TablePage() -> impl IntoView {
    view! {
        <h1>"Table"</h1>
        <p class="description">"A responsive table component."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box" style="align-items:stretch">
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
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-table".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::table::*;

view! {
    <Table>
        <TableHeader>
            <TableRow><TableHead>"Name"</TableHead></TableRow>
        </TableHeader>
        <TableBody>
            <TableRow><TableCell>"Alice"</TableCell></TableRow>
        </TableBody>
    </Table>
}"#.to_string() />
    }
}
