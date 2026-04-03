mod pages;

use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::hooks::use_location;
use leptos_router::path;
use web_sys::wasm_bindgen::JsCast;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

// ---------------------------------------------------------------------------
// Navigation config
// ---------------------------------------------------------------------------

const PAGE_ORDER: &[(&str, &str)] = &[
    ("Introduction", "/"),
    // Getting Started
    ("Installation", "/docs/installation"),
    ("Theming", "/docs/theming"),
    // Components
    ("Accordion", "/docs/components/accordion"),
    ("Alert", "/docs/components/alert"),
    ("Alert Dialog", "/docs/components/alert-dialog"),
    ("Avatar", "/docs/components/avatar"),
    ("Badge", "/docs/components/badge"),
    ("Breadcrumb", "/docs/components/breadcrumb"),
    ("Button", "/docs/components/button"),
    ("Card", "/docs/components/card"),
    ("Checkbox", "/docs/components/checkbox"),
    ("Collapsible", "/docs/components/collapsible"),
    ("Context Menu", "/docs/components/context-menu"),
    ("Dialog", "/docs/components/dialog"),
    ("Drawer", "/docs/components/drawer"),
    ("Dropdown Menu", "/docs/components/dropdown-menu"),
    ("Form", "/docs/components/form"),
    ("Hover Card", "/docs/components/hover-card"),
    ("Input", "/docs/components/input"),
    ("Input Group", "/docs/components/input-group"),
    ("Kbd", "/docs/components/kbd"),
    ("Label", "/docs/components/label"),
    ("Menubar", "/docs/components/menubar"),
    ("Navigation Menu", "/docs/components/navigation-menu"),
    ("OTP Field", "/docs/components/otp-field"),
    ("Pagination", "/docs/components/pagination"),
    ("Popover", "/docs/components/popover"),
    ("Progress", "/docs/components/progress"),
    ("Radio Group", "/docs/components/radio-group"),
    ("Scroll Area", "/docs/components/scroll-area"),
    ("Select", "/docs/components/select"),
    ("Separator", "/docs/components/separator"),
    ("Sheet", "/docs/components/sheet"),
    ("Skeleton", "/docs/components/skeleton"),
    ("Slider", "/docs/components/slider"),
    ("Spinner", "/docs/components/spinner"),
    ("Switch", "/docs/components/switch"),
    ("Table", "/docs/components/table"),
    ("Tabs", "/docs/components/tabs"),
    ("Textarea", "/docs/components/textarea"),
    ("Toast", "/docs/components/toast"),
    ("Toggle", "/docs/components/toggle"),
    ("Toggle Group", "/docs/components/toggle-group"),
    ("Tooltip", "/docs/components/tooltip"),
];

struct SidebarSection {
    title: &'static str,
    items: &'static [(&'static str, &'static str)],
}

const SIDEBAR_SECTIONS: &[SidebarSection] = &[
    SidebarSection {
        title: "Getting Started",
        items: &[
            ("Introduction", "/"),
            ("Installation", "/docs/installation"),
            ("Theming", "/docs/theming"),
        ],
    },
    SidebarSection {
        title: "Components",
        items: &[
            ("Accordion", "/docs/components/accordion"),
            ("Alert", "/docs/components/alert"),
            ("Alert Dialog", "/docs/components/alert-dialog"),
            ("Avatar", "/docs/components/avatar"),
            ("Badge", "/docs/components/badge"),
            ("Breadcrumb", "/docs/components/breadcrumb"),
            ("Button", "/docs/components/button"),
            ("Card", "/docs/components/card"),
            ("Checkbox", "/docs/components/checkbox"),
            ("Collapsible", "/docs/components/collapsible"),
            ("Context Menu", "/docs/components/context-menu"),
            ("Dialog", "/docs/components/dialog"),
            ("Drawer", "/docs/components/drawer"),
            ("Dropdown Menu", "/docs/components/dropdown-menu"),
            ("Form", "/docs/components/form"),
            ("Hover Card", "/docs/components/hover-card"),
            ("Input", "/docs/components/input"),
            ("Input Group", "/docs/components/input-group"),
            ("Kbd", "/docs/components/kbd"),
            ("Label", "/docs/components/label"),
            ("Menubar", "/docs/components/menubar"),
            ("Navigation Menu", "/docs/components/navigation-menu"),
            ("OTP Field", "/docs/components/otp-field"),
            ("Pagination", "/docs/components/pagination"),
            ("Popover", "/docs/components/popover"),
            ("Progress", "/docs/components/progress"),
            ("Radio Group", "/docs/components/radio-group"),
            ("Scroll Area", "/docs/components/scroll-area"),
            ("Select", "/docs/components/select"),
            ("Separator", "/docs/components/separator"),
            ("Sheet", "/docs/components/sheet"),
            ("Skeleton", "/docs/components/skeleton"),
            ("Slider", "/docs/components/slider"),
            ("Spinner", "/docs/components/spinner"),
            ("Switch", "/docs/components/switch"),
            ("Table", "/docs/components/table"),
            ("Tabs", "/docs/components/tabs"),
            ("Textarea", "/docs/components/textarea"),
            ("Toast", "/docs/components/toast"),
            ("Toggle", "/docs/components/toggle"),
            ("Toggle Group", "/docs/components/toggle-group"),
            ("Tooltip", "/docs/components/tooltip"),
        ],
    },
];

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

#[component]
fn App() -> impl IntoView {
    let mobile_open = RwSignal::new(false);
    provide_context(mobile_open);

    view! {
        <Router>
            <AppInner />
        </Router>
    }
}

#[component]
fn AppInner() -> impl IntoView {
    let mobile_open = expect_context::<RwSignal<bool>>();

    let location = use_location();
    Effect::new(move |_| {
        let _ = location.pathname.get();
        mobile_open.set(false);
    });

    view! {
        <SiteHeader />
        <div class="docs-layout">
            <div class="sidebar-overlay"
                class:open=move || mobile_open.get()
                on:click=move |_| mobile_open.set(false)
            />
            <DocsSidebar />
            <div class="docs-main">
                <div class="docs-content component-page">
                    <Routes fallback=|| view! { <p>"Page not found"</p> }>
                        <Route path=path!("/") view=pages::home::HomePage />
                        <Route path=path!("/docs/components/button") view=pages::button::ButtonPage />
                        <Route path=path!("/docs/components/card") view=pages::card::CardPage />
                        <Route path=path!("/docs/components/input") view=pages::input::InputPage />
                        <Route path=path!("/docs/components/badge") view=pages::badge::BadgePage />
                        <Route path=path!("/docs/components/alert") view=pages::alert::AlertPage />
                        <Route path=path!("/docs/components/accordion") view=pages::accordion::AccordionPage />
                        <Route path=path!("/docs/components/tabs") view=pages::tabs::TabsPage />
                        <Route path=path!("/docs/components/dialog") view=pages::dialog::DialogPage />
                        <Route path=path!("/docs/components/checkbox") view=pages::checkbox::CheckboxPage />
                        <Route path=path!("/docs/components/switch") view=pages::switch::SwitchPage />
                        <Route path=path!("/docs/components/separator") view=pages::separator::SeparatorPage />
                        <Route path=path!("/docs/components/avatar") view=pages::avatar::AvatarPage />
                        <Route path=path!("/docs/components/progress") view=pages::progress::ProgressPage />
                        <Route path=path!("/docs/components/label") view=pages::label::LabelPage />
                        <Route path=path!("/docs/components/skeleton") view=pages::skeleton::SkeletonPage />
                        <Route path=path!("/docs/components/textarea") view=pages::textarea::TextareaPage />
                        <Route path=path!("/docs/components/toggle") view=pages::toggle::TogglePage />
                        <Route path=path!("/docs/components/slider") view=pages::slider::SliderPage />
                        <Route path=path!("/docs/components/select") view=pages::select::SelectPage />
                        <Route path=path!("/docs/components/table") view=pages::table::TablePage />
                        <Route path=path!("/docs/components/tooltip") view=pages::tooltip::TooltipPage />
                        <Route path=path!("/docs/components/popover") view=pages::popover::PopoverPage />
                    </Routes>
                    <DocsPagination />
                </div>
                <TableOfContents />
            </div>
        </div>
        <SiteFooter />
    }
}

// ---------------------------------------------------------------------------
// Site Header
// ---------------------------------------------------------------------------

#[component]
fn SiteHeader() -> impl IntoView {
    let mobile_open = expect_context::<RwSignal<bool>>();
    let (is_dark, set_dark) = signal(false);

    let toggle_theme = move |_| {
        let new_dark = !is_dark.get();
        set_dark.set(new_dark);
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            if new_dark {
                let _ = el.class_list().add_1("dark");
            } else {
                let _ = el.class_list().remove_1("dark");
            }
        }
    };

    view! {
        <header class="site-header">
            <div class="site-header-inner">
                <button class="mobile-menu-btn"
                    on:click=move |_| mobile_open.set(!mobile_open.get())
                    aria-label="Toggle menu"
                >
                    <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <line x1="4" x2="20" y1="12" y2="12"/>
                        <line x1="4" x2="20" y1="6" y2="6"/>
                        <line x1="4" x2="20" y1="18" y2="18"/>
                    </svg>
                </button>
                <a href="/" class="site-header-logo">
                    <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <path d="m12 3-1.912 5.813a2 2 0 0 1-1.275 1.275L3 12l5.813 1.912a2 2 0 0 1 1.275 1.275L12 21l1.912-5.813a2 2 0 0 1 1.275-1.275L21 12l-5.813-1.912a2 2 0 0 1-1.275-1.275L12 3Z"/>
                    </svg>
                    "rustcn"
                </a>
                <nav class="site-header-nav">
                    <a href="/">"Docs"</a>
                    <a href="/docs/components/button">"Components"</a>
                </nav>
                <div class="site-header-right">
                    <a href="https://github.com/RantAI-dev/rustcn" target="_blank" class="github-link" aria-label="GitHub">
                        <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                            <path d="M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"/>
                        </svg>
                    </a>
                    <button class="theme-toggle" on:click=toggle_theme aria-label="Toggle theme">
                        {move || if is_dark.get() {
                            view! {
                                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                    <circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>
                                </svg>
                            }.into_any()
                        } else {
                            view! {
                                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                    <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>
                                </svg>
                            }.into_any()
                        }}
                    </button>
                </div>
            </div>
        </header>
    }
}

// ---------------------------------------------------------------------------
// Sidebar
// ---------------------------------------------------------------------------

#[component]
fn DocsSidebar() -> impl IntoView {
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

// ---------------------------------------------------------------------------
// Table of Contents (right sidebar)
// ---------------------------------------------------------------------------

#[component]
fn TableOfContents() -> impl IntoView {
    let location = use_location();
    let (headings, set_headings) = signal::<Vec<(String, String, bool)>>(vec![]);

    Effect::new(move |_| {
        let _ = location.pathname.get();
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

    view! {
        <div class="docs-toc">
            <Show when=move || !headings.get().is_empty()>
                <div class="docs-toc-title">"On This Page"</div>
                {move || headings.get().into_iter().map(|(id, text, is_h3)| {
                    let href = format!("#{}", id);
                    view! { <a href=href class:indent=is_h3>{text}</a> }
                }).collect_view()}
            </Show>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Pagination
// ---------------------------------------------------------------------------

#[component]
fn DocsPagination() -> impl IntoView {
    let location = use_location();

    let nav = move || {
        let path = location.pathname.get();
        let idx = PAGE_ORDER.iter().position(|(_, p)| *p == path.as_str());
        let prev = idx.and_then(|i| if i > 0 { PAGE_ORDER.get(i - 1) } else { None });
        let next = idx.and_then(|i| PAGE_ORDER.get(i + 1));
        (prev.copied(), next.copied())
    };

    view! {
        <div class="docs-pagination">
            <div>
                {move || {
                    let (prev, _) = nav();
                    prev.map(|(name, href)| view! {
                        <a href=href>
                            <div class="direction">"Previous"</div>
                            <div class="page-title">{name}</div>
                        </a>
                    })
                }}
            </div>
            <div style="text-align:right">
                {move || {
                    let (_, next) = nav();
                    next.map(|(name, href)| view! {
                        <a href=href>
                            <div class="direction">"Next"</div>
                            <div class="page-title">{name}</div>
                        </a>
                    })
                }}
            </div>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Footer
// ---------------------------------------------------------------------------

#[component]
fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="site-footer-inner">
                <p>"Built by " <a href="https://rantai.dev" target="_blank">"RantAI"</a> ". The source code is available on " <a href="https://github.com/RantAI-dev/rustcn" target="_blank">"GitHub"</a> "."</p>
            </div>
        </footer>
    }
}

// ---------------------------------------------------------------------------
// Reusable CodeBlock
// ---------------------------------------------------------------------------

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
