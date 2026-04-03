use leptos::prelude::*;
use super::CodeBlock;

#[component]
pub fn ComponentPreview(
    children: TypedChildrenFn<impl IntoView + 'static>,
    #[prop(into, optional)] code: Option<String>,
) -> impl IntoView {
    let children = children.into_inner();
    let (active_tab, set_active_tab) = signal("preview");

    view! {
        <div>
            <div class="preview-tabs">
                <button
                    class="preview-tab"
                    class:active=move || active_tab.get() == "preview"
                    on:click=move |_| set_active_tab.set("preview")
                >
                    "Preview"
                </button>
                <button
                    class="preview-tab"
                    class:active=move || active_tab.get() == "code"
                    on:click=move |_| set_active_tab.set("code")
                >
                    "Code"
                </button>
            </div>
            <div
                class="preview-box"
                style:display=move || if active_tab.get() == "preview" { "flex" } else { "none" }
            >
                {children()}
            </div>
            {code.map(|c| {
                view! {
                    <div style:display=move || if active_tab.get() == "code" { "block" } else { "none" }>
                        <CodeBlock code=c />
                    </div>
                }
            })}
        </div>
    }
}
