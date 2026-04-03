use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::nav::SIDEBAR_SECTIONS;

#[component]
pub fn DocsSidebar() -> impl IntoView {
    let mobile_open = expect_context::<RwSignal<bool>>();
    let location = use_location();
    let (search, set_search) = signal(String::new());

    view! {
        <nav class="docs-sidebar" class:open=move || mobile_open.get()>
            <div class="docs-sidebar-inner">
                <div class="sidebar-search">
                    <input
                        type="text"
                        placeholder="Search components..."
                        on:input=move |ev| {
                            let target: web_sys::HtmlInputElement = event_target(&ev);
                            set_search.set(target.value().to_lowercase());
                        }
                    />
                </div>

                {SIDEBAR_SECTIONS.iter().map(|section| {
                    view! {
                        <div class="sidebar-section-title">{section.title}</div>
                        {section.items.iter().map(|(title, href)| {
                            let href_owned = href.to_string();
                            let title_lower = title.to_lowercase();
                            view! {
                                <a href=*href class="sidebar-link"
                                    class:active=move || location.pathname.get() == href_owned
                                    style:display=move || {
                                        let q = search.get();
                                        if q.is_empty() || title_lower.contains(&q) { "flex" } else { "none" }
                                    }
                                >
                                    {*title}
                                </a>
                            }
                        }).collect_view()}
                    }
                }).collect_view()}
            </div>
        </nav>
    }
}
