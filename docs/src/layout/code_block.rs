use leptos::prelude::*;
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn CodeBlock(
    #[prop(into)] code: String,
    #[prop(into, optional)] lang: Option<String>,
) -> impl IntoView {
    let (copied, set_copied) = signal(false);
    let code_for_copy = code.clone();

    let on_copy = move |_| {
        if let Some(window) = web_sys::window() {
            let nav = window.navigator();
            let clipboard = nav.clipboard();
            let _ = clipboard.write_text(&code_for_copy);
            set_copied.set(true);
            let cb = wasm_bindgen::closure::Closure::once(move || {
                set_copied.set(false);
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                2000,
            );
            cb.forget();
        }
    };

    view! {
        <div class="code-block">
            <div class="code-block-header">
                <span class="code-block-lang">{lang.unwrap_or_else(|| "rust".into())}</span>
                <button class="copy-btn" class:copied=move || copied.get() on:click=on_copy>
                    {move || if copied.get() { "Copied!" } else { "Copy" }}
                </button>
            </div>
            <pre>{code}</pre>
        </div>
    }
}
