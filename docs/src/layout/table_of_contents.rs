use leptos::prelude::*;
use leptos_router::hooks::use_location;
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn TableOfContents() -> impl IntoView {
    let location = use_location();
    let (headings, set_headings) = signal::<Vec<(String, String, bool)>>(vec![]);
    let (active_id, set_active_id) = signal::<Option<String>>(None);

    // Collect headings on route change
    Effect::new(move |_| {
        let _ = location.pathname.get();
        set_active_id.set(None);
        if let Some(window) = web_sys::window() {
            let cb = wasm_bindgen::closure::Closure::once(move || {
                if let Some(document) = web_sys::window().and_then(|w| w.document())
                    && let Ok(nodes) =
                        document.query_selector_all(".docs-content h2[id], .docs-content h3[id]")
                {
                    let mut items = vec![];
                    for i in 0..nodes.length() {
                        if let Some(node) = nodes.item(i)
                            && let Ok(el) = node.dyn_into::<web_sys::HtmlElement>()
                        {
                            let id = el.id();
                            let text = el.inner_text();
                            let is_h3 = el.tag_name() == "H3";
                            if !id.is_empty() {
                                items.push((id, text, is_h3));
                            }
                        }
                    }
                    set_headings.set(items);
                }
            });
            let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
            cb.forget();
        }
    });

    // IntersectionObserver for active heading tracking
    Effect::new(move |_| {
        let items = headings.get();
        if items.is_empty() {
            return;
        }

        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };

        let callback = wasm_bindgen::closure::Closure::<dyn Fn(js_sys::Array)>::new(
            move |entries: js_sys::Array| {
                for i in 0..entries.length() {
                    let entry: web_sys::IntersectionObserverEntry =
                        entries.get(i).unchecked_into();
                    if entry.is_intersecting() {
                        let target = entry.target();
                        let id = target.id();
                        if !id.is_empty() {
                            set_active_id.set(Some(id));
                        }
                    }
                }
            },
        );

        let options = web_sys::IntersectionObserverInit::new();
        options.set_root_margin("0px 0px -80% 0px");

        let observer = web_sys::IntersectionObserver::new_with_options(
            callback.as_ref().unchecked_ref(),
            &options,
        );

        if let Ok(observer) = observer {
            for (id, _, _) in &items {
                if let Ok(Some(el)) = document.query_selector(&format!("#{}", id)) {
                    observer.observe(&el);
                }
            }
        }

        // Leak the closure so it stays alive for the observer
        callback.forget();
    });

    view! {
        <div class="docs-toc">
            <Show when=move || !headings.get().is_empty()>
                <div class="docs-toc-title">"On This Page"</div>
                {move || headings.get().into_iter().map(|(id, text, is_h3)| {
                    let href = format!("#{}", id);
                    let id_clone = id.clone();
                    view! {
                        <a
                            href=href
                            class:indent=is_h3
                            class:active=move || {
                                active_id.get().as_deref() == Some(id_clone.as_str())
                            }
                        >
                            {text}
                        </a>
                    }
                }).collect_view()}
            </Show>
        </div>
    }
}
