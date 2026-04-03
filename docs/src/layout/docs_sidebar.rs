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
            <div class="docs-sidebar-inner no-scrollbar">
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
                    let section_title = section.title.to_string();
                    view! {
                        <section class="sidebar-group">
                            <div class="sidebar-group-label">{section.title}</div>
                            <div class="sidebar-menu" aria-label=section_title>
                                {section.items.iter().map(|(title, href)| {
                                    let href_owned = href.to_string();
                                    let title_lower = title.to_lowercase();
                                    let is_components_link = *href == "/docs/components/accordion" && *title == "Components";
                                    view! {
                                        <a href=*href class="sidebar-menu-button"
                                            class:active=move || {
                                                let path = location.pathname.get();
                                                if is_components_link {
                                                    path.starts_with("/docs/components")
                                                } else if href_owned == "/" {
                                                    path == "/"
                                                } else {
                                                    path == href_owned
                                                }
                                            }
                                            style:display=move || {
                                                let q = search.get();
                                                if q.is_empty() || title_lower.contains(&q) { "flex" } else { "none" }
                                            }
                                        >
                                            <span class="sidebar-menu-button-text">{*title}</span>
                                        </a>
                                    }
                                }).collect_view()}
                            </div>
                        </section>
                    }
                }).collect_view()}
            </div>
        </nav>
    }
}
