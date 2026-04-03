use leptos::prelude::*;

#[component]
pub fn ComponentPreview(
    children: TypedChildrenFn<impl IntoView + 'static>,
    #[prop(into, optional)] code: Option<String>,
) -> impl IntoView {
    let children = children.into_inner();
    let (active_tab, set_active_tab) = signal("preview");

    let code_block = code.map(|c| {
        let code_clone = c.clone();
        (c, code_clone)
    });

    view! {
        <div class="component-preview">
            <div class="component-preview-tabs">
                <button
                    class="component-preview-tab"
                    class:active=move || active_tab.get() == "preview"
                    on:click=move |_| set_active_tab.set("preview")
                >
                    "Preview"
                </button>
                <button
                    class="component-preview-tab"
                    class:active=move || active_tab.get() == "code"
                    on:click=move |_| set_active_tab.set("code")
                >
                    "Code"
                </button>
            </div>
            <div
                class="component-preview-content"
                style:display=move || if active_tab.get() == "preview" { "flex" } else { "none" }
            >
                {children()}
            </div>
            {code_block.map(|(code, _)| {
                view! {
                    <div
                        class="component-preview-code"
                        style:display=move || if active_tab.get() == "code" { "block" } else { "none" }
                    >
                        <pre>{code}</pre>
                    </div>
                }
            })}
        </div>
    }
}
