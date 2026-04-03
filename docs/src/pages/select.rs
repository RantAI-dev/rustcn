use leptos::prelude::*;
use crate::CodeBlock;

#[component]
pub fn SelectPage() -> impl IntoView {
    view! {
        <h1>"Select"</h1>
        <p class="description">"Displays a list of options for the user to pick from — triggered by a button."</p>

        <h2 id="preview">"Preview"</h2>
        <div class="preview-box">
            <p style="font-size:0.875rem;color:hsl(var(--muted-foreground))">"Interactive preview coming soon."</p>
        </div>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-select".to_string() lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=r#"use rustcn_ui::select::*;

view! {
    <Select>
        <SelectTrigger>
            <SelectValue placeholder="Select a fruit".to_string() />
        </SelectTrigger>
        <SelectContent>
            <SelectItem value="apple">"Apple"</SelectItem>
            <SelectItem value="banana">"Banana"</SelectItem>
            <SelectItem value="cherry">"Cherry"</SelectItem>
        </SelectContent>
    </Select>
}"#.to_string() />
    }
}
