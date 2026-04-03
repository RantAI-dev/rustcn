# Docs Site: shadcn 1:1 Parity Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rebuild the rustcn docs site to be a pixel-perfect 1:1 clone of shadcn/ui v4 docs, serving as both documentation and a live integration test of all rustcn components.

**Architecture:** Leptos 0.8 CSR app served by Trunk on port 15800. Three-column layout (sidebar + content + TOC) matching shadcn's CSS grid. Pages defined as Leptos components with inline demos. No MDX — all content is Rust code. Tailwind CSS v4 for styling with `cn-*` component classes.

**Tech Stack:** Leptos 0.8, Trunk, Tailwind CSS v4, rustcn-ui (facade crate), leptix primitives

**Reference:** `/home/shiro/rantai/rustcn/shadcn-ref/apps/v4/` (cloned shadcn repo)

---

## File Structure

### Layout & Shared Components (new files)
- Create: `docs/src/layout/mod.rs` — re-exports layout components
- Create: `docs/src/layout/site_header.rs` — header with logo, nav, GitHub, theme toggle
- Create: `docs/src/layout/docs_sidebar.rs` — left sidebar with sections + search filter
- Create: `docs/src/layout/table_of_contents.rs` — right TOC with IntersectionObserver active heading
- Create: `docs/src/layout/docs_pagination.rs` — previous/next page navigation
- Create: `docs/src/layout/site_footer.rs` — footer with attribution
- Create: `docs/src/layout/code_block.rs` — code block with copy button + language tag
- Create: `docs/src/layout/component_preview.rs` — preview wrapper (Preview/Code tabs, bordered container)
- Create: `docs/src/layout/page_header.rs` — reusable h1 + description for all pages

### Page Files (new component pages to create)
- Create: `docs/src/pages/installation.rs` — installation guide
- Create: `docs/src/pages/theming.rs` — theming/CSS variables reference
- Create: `docs/src/pages/alert_dialog.rs`
- Create: `docs/src/pages/aspect_ratio.rs`
- Create: `docs/src/pages/breadcrumb.rs`
- Create: `docs/src/pages/collapsible.rs`
- Create: `docs/src/pages/context_menu.rs`
- Create: `docs/src/pages/drawer.rs`
- Create: `docs/src/pages/dropdown_menu.rs`
- Create: `docs/src/pages/hover_card.rs`
- Create: `docs/src/pages/input_group.rs`
- Create: `docs/src/pages/kbd.rs`
- Create: `docs/src/pages/menubar.rs`
- Create: `docs/src/pages/navigation_menu.rs`
- Create: `docs/src/pages/otp_field.rs`
- Create: `docs/src/pages/pagination_page.rs`
- Create: `docs/src/pages/radio_group.rs`
- Create: `docs/src/pages/scroll_area.rs`
- Create: `docs/src/pages/sheet.rs`
- Create: `docs/src/pages/spinner.rs`
- Create: `docs/src/pages/toast.rs`
- Create: `docs/src/pages/toggle_group.rs`
- Create: `docs/src/pages/form.rs`

### Existing Files to Modify
- Modify: `docs/src/main.rs` — replace monolith layout with modular layout, add all new routes
- Modify: `docs/src/pages/mod.rs` — add all new module declarations
- Modify: `docs/style.css` — update layout CSS to match shadcn grid system, update component classes
- Modify: `docs/src/pages/button.rs` — refactor to use shared `PageHeader` + `ComponentPreview`
- Modify: all 23 existing page files — refactor to use shared layout components

---

## Task 1: Extract Layout Components from main.rs

Split the monolith `main.rs` into focused layout modules. This is the foundation everything else builds on.

**Files:**
- Create: `docs/src/layout/mod.rs`
- Create: `docs/src/layout/site_header.rs`
- Create: `docs/src/layout/docs_sidebar.rs`
- Create: `docs/src/layout/table_of_contents.rs`
- Create: `docs/src/layout/docs_pagination.rs`
- Create: `docs/src/layout/site_footer.rs`
- Create: `docs/src/layout/code_block.rs`
- Create: `docs/src/layout/component_preview.rs`
- Create: `docs/src/layout/page_header.rs`
- Modify: `docs/src/main.rs`

- [ ] **Step 1: Create `docs/src/layout/mod.rs`**

```rust
pub mod site_header;
pub mod docs_sidebar;
pub mod table_of_contents;
pub mod docs_pagination;
pub mod site_footer;
pub mod code_block;
pub mod component_preview;
pub mod page_header;

pub use site_header::SiteHeader;
pub use docs_sidebar::DocsSidebar;
pub use table_of_contents::TableOfContents;
pub use docs_pagination::DocsPagination;
pub use site_footer::SiteFooter;
pub use code_block::CodeBlock;
pub use component_preview::ComponentPreview;
pub use page_header::PageHeader;
```

- [ ] **Step 2: Create `docs/src/layout/site_header.rs`**

Move `SiteHeader` from `main.rs` into its own file. Match shadcn's header structure:
- Sticky, z-50, `bg-background`
- Mobile hamburger (hidden on lg+)
- Logo button (hidden below lg) — star icon + "rustcn"
- `MainNav` links: Docs, Components (hidden below lg)
- Right section: GitHub icon, separator, theme toggle
- Use `--header-height` CSS variable

```rust
use leptos::prelude::*;
use leptos_router::hooks::use_location;
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn SiteHeader() -> impl IntoView {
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

    let location = use_location();
    let is_docs_active = move || {
        let p = location.pathname.get();
        p == "/" || p.starts_with("/docs/installation") || p.starts_with("/docs/theming")
    };
    let is_components_active = move || location.pathname.get().starts_with("/docs/components");

    view! {
        <header class="sticky top-0 z-50 w-full bg-background">
            <div class="container-wrapper px-6">
                <div class="flex h-(--header-height) items-center">
                    // Mobile menu button — visible below lg
                    <button
                        class="inline-flex items-center justify-center size-8 rounded-md text-foreground hover:bg-accent transition-colors cursor-pointer border-0 bg-transparent lg:hidden"
                        on:click=move |_| mobile_open.set(!mobile_open.get())
                        aria-label="Toggle menu"
                    >
                        <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                            <line x1="4" x2="20" y1="12" y2="12"/>
                            <line x1="4" x2="20" y1="6" y2="6"/>
                            <line x1="4" x2="20" y1="18" y2="18"/>
                        </svg>
                    </button>
                    // Logo — visible on lg+
                    <a href="/" class="hidden lg:flex items-center justify-center size-8 rounded-md hover:bg-accent transition-colors">
                        <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                            <path d="m12 3-1.912 5.813a2 2 0 0 1-1.275 1.275L3 12l5.813 1.912a2 2 0 0 1 1.275 1.275L12 21l1.912-5.813a2 2 0 0 1 1.275-1.275L21 12l-5.813-1.912a2 2 0 0 1-1.275-1.275L12 3Z"/>
                        </svg>
                        <span class="sr-only">"rustcn"</span>
                    </a>
                    // Main nav — visible on lg+
                    <nav class="hidden lg:flex items-center gap-4 text-sm ml-4">
                        <a href="/docs/installation"
                            class=move || if is_docs_active() { "text-foreground transition-colors no-underline" } else { "text-muted-foreground hover:text-foreground transition-colors no-underline" }
                        >"Docs"</a>
                        <a href="/docs/components/accordion"
                            class=move || if is_components_active() { "text-foreground transition-colors no-underline" } else { "text-muted-foreground hover:text-foreground transition-colors no-underline" }
                        >"Components"</a>
                    </nav>
                    // Right section
                    <div class="ml-auto flex items-center gap-2">
                        <div class="mx-2 hidden lg:block h-4 w-px bg-border" />
                        <a href="https://github.com/RantAI-dev/rustcn" target="_blank"
                            class="inline-flex items-center justify-center size-8 rounded-md text-muted-foreground hover:text-foreground transition-colors no-underline"
                            aria-label="GitHub"
                        >
                            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                                <path d="M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"/>
                            </svg>
                        </a>
                        <div class="h-4 w-px bg-border" />
                        <button
                            class="inline-flex items-center justify-center rounded-md size-8 text-muted-foreground hover:text-foreground hover:bg-accent transition-colors cursor-pointer border-0 bg-transparent"
                            on:click=toggle_theme aria-label="Toggle theme"
                        >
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
            </div>
        </header>
    }
}
```

- [ ] **Step 3: Create `docs/src/layout/docs_sidebar.rs`**

Port the sidebar. Match shadcn's sidebar structure:
- Sticky, positioned below header
- Gradient fade at top and bottom edges
- Vertical separator line on right edge
- "Sections" group label with top-level links (Introduction, Components, Installation, Theming)
- "Components" group label with all component links
- Active state: `border-accent bg-accent` matching shadcn's `data-[active=true]` style
- Search filter input
- Mobile overlay support

Use the existing `SIDEBAR_SECTIONS` and `PAGE_ORDER` data from `main.rs`, moved into a `docs/src/nav.rs` data file.

```rust
use leptos::prelude::*;
use leptos_router::hooks::use_location;
use crate::nav::{SIDEBAR_SECTIONS, SidebarSection};

#[component]
pub fn DocsSidebar() -> impl IntoView {
    let mobile_open = expect_context::<RwSignal<bool>>();
    let location = use_location();
    let (search, set_search) = signal(String::new());

    view! {
        <nav class="docs-sidebar" class:open=move || mobile_open.get()>
            // Top gradient fade
            <div class="absolute top-0 z-10 h-8 w-full shrink-0 bg-linear-to-b from-background via-background/80 to-transparent" />
            // Right border line
            <div class="absolute top-0 right-0 bottom-0 hidden h-full w-px bg-linear-to-b from-transparent via-border to-transparent lg:flex" />
            <div class="docs-sidebar-inner no-scrollbar">
                <div class="sidebar-search">
                    <input
                        type="text"
                        placeholder="Search..."
                        on:input=move |ev| {
                            let target: web_sys::HtmlInputElement = leptos::ev::event_target(&ev);
                            set_search.set(target.value().to_lowercase());
                        }
                    />
                </div>

                {SIDEBAR_SECTIONS.iter().map(|section| {
                    view! {
                        <div class="sidebar-group">
                            <div class="sidebar-group-label">{section.title}</div>
                            <div class="sidebar-menu">
                                {section.items.iter().map(|(title, href)| {
                                    let href_owned = href.to_string();
                                    let title_lower = title.to_lowercase();
                                    let is_active = move || {
                                        let path = location.pathname.get();
                                        if *href == "/" { path == "/" } else { path == href_owned }
                                    };
                                    view! {
                                        <a href=*href
                                            class="sidebar-menu-button"
                                            class:active=is_active
                                            style:display=move || {
                                                let q = search.get();
                                                if q.is_empty() || title_lower.contains(&q) { "flex" } else { "none" }
                                            }
                                        >
                                            {*title}
                                        </a>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
            // Bottom gradient fade
            <div class="sticky -bottom-1 z-10 h-16 shrink-0 bg-linear-to-t from-background via-background/80 to-transparent" />
        </nav>
    }
}
```

- [ ] **Step 4: Create `docs/src/layout/table_of_contents.rs`**

Port the TOC. Match shadcn's IntersectionObserver-based active heading tracking:
- "On This Page" label (text-xs, text-muted-foreground)
- Links with depth-based indentation (`data-[depth=3]:pl-4`)
- Active state: `font-medium text-foreground`
- Uses IntersectionObserver with `rootMargin: "0px 0px -80% 0px"` to track which heading is in view
- Sticky positioning below header
- Hidden below xl breakpoint

```rust
use leptos::prelude::*;
use leptos_router::hooks::use_location;
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn TableOfContents() -> impl IntoView {
    let location = use_location();
    let (headings, set_headings) = signal::<Vec<(String, String, u8)>>(vec![]);
    let (active_id, set_active_id) = signal(String::new());

    // Collect headings on route change
    Effect::new(move |_| {
        let _ = location.pathname.get();
        if let Some(window) = web_sys::window() {
            let set_h = set_headings;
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
                            let depth: u8 = if el.tag_name() == "H3" { 3 } else { 2 };
                            if !id.is_empty() {
                                items.push((id, text, depth));
                            }
                        }
                    }
                    set_h.set(items);
                }
            });
            let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
            cb.forget();
        }
    });

    // Set up IntersectionObserver for active heading tracking
    Effect::new(move |_| {
        let hs = headings.get();
        if hs.is_empty() { return; }
        let set_aid = set_active_id;

        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            let cb = wasm_bindgen::closure::Closure::<dyn Fn(js_sys::Array, web_sys::IntersectionObserver)>::new(
                move |entries: js_sys::Array, _observer: web_sys::IntersectionObserver| {
                    for i in 0..entries.length() {
                        if let Ok(entry) = entries.get(i).dyn_into::<web_sys::IntersectionObserverEntry>() {
                            if entry.is_intersecting() {
                                set_aid.set(entry.target().id());
                            }
                        }
                    }
                },
            );

            let mut options = web_sys::IntersectionObserverInit::new();
            options.root_margin("0px 0px -80% 0px");

            if let Ok(observer) = web_sys::IntersectionObserver::new_with_options(
                cb.as_ref().unchecked_ref(),
                &options,
            ) {
                for (id, _, _) in &hs {
                    if let Ok(Some(el)) = document.query_selector(&format!("#{id}")) {
                        observer.observe(&el);
                    }
                }
            }
            cb.forget();
        }
    });

    view! {
        <div class="docs-toc">
            <Show when=move || !headings.get().is_empty()>
                <div class="flex flex-col gap-2 p-4 pt-0 text-sm">
                    <p class="sticky top-0 h-6 bg-background text-xs font-medium text-muted-foreground">"On This Page"</p>
                    {move || headings.get().into_iter().map(|(id, text, depth)| {
                        let href = format!("#{id}");
                        let id_clone = id.clone();
                        view! {
                            <a href=href
                                class="text-[0.8rem] text-muted-foreground transition-colors hover:text-foreground no-underline"
                                class:font-medium=move || active_id.get() == id_clone
                                class:text-foreground=move || active_id.get() == id
                                data-depth=depth
                                style:padding-left=move || if depth == 3 { "1rem" } else { "0" }
                            >
                                {text}
                            </a>
                        }
                    }).collect_view()}
                </div>
            </Show>
        </div>
    }
}
```

- [ ] **Step 5: Create `docs/src/layout/docs_pagination.rs`**

Port pagination. Match shadcn's prev/next buttons:
- Horizontal flex with justify-between
- Each button shows direction label ("Previous"/"Next") and page title
- Left-aligned for previous, right-aligned for next
- Use `variant="outline"` style buttons

```rust
use leptos::prelude::*;
use leptos_router::hooks::use_location;
use crate::nav::PAGE_ORDER;

#[component]
pub fn DocsPagination() -> impl IntoView {
    let location = use_location();

    let nav = move || {
        let path = location.pathname.get();
        let idx = PAGE_ORDER.iter().position(|(_, p)| *p == path.as_str());
        let prev = idx.and_then(|i| if i > 0 { PAGE_ORDER.get(i - 1) } else { None });
        let next = idx.and_then(|i| PAGE_ORDER.get(i + 1));
        (prev.copied(), next.copied())
    };

    view! {
        <div class="flex items-center justify-between gap-2 pt-6">
            <div>
                {move || {
                    let (prev, _) = nav();
                    prev.map(|(name, href)| view! {
                        <a href=href class="inline-flex flex-col items-start gap-1 rounded-lg border px-4 py-3 text-sm no-underline hover:bg-accent transition-colors">
                            <span class="text-xs text-muted-foreground">"Previous"</span>
                            <span class="font-medium text-foreground">{name}</span>
                        </a>
                    })
                }}
            </div>
            <div>
                {move || {
                    let (_, next) = nav();
                    next.map(|(name, href)| view! {
                        <a href=href class="inline-flex flex-col items-end gap-1 rounded-lg border px-4 py-3 text-sm no-underline hover:bg-accent transition-colors">
                            <span class="text-xs text-muted-foreground">"Next"</span>
                            <span class="font-medium text-foreground">{name}</span>
                        </a>
                    })
                }}
            </div>
        </div>
    }
}
```

- [ ] **Step 6: Create `docs/src/layout/site_footer.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="flex h-14 items-center justify-between px-4">
                <div class="w-full text-center text-xs leading-loose text-muted-foreground sm:text-sm">
                    "Built by "
                    <a href="https://rantai.dev" target="_blank" class="font-medium underline underline-offset-4">"RantAI"</a>
                    ". The source code is available on "
                    <a href="https://github.com/RantAI-dev/rustcn" target="_blank" class="font-medium underline underline-offset-4">"GitHub"</a>
                    "."
                </div>
            </div>
        </footer>
    }
}
```

- [ ] **Step 7: Create `docs/src/layout/code_block.rs`**

Same as existing but extracted to its own file:

```rust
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
            let cb = wasm_bindgen::closure::Closure::once(move || set_copied.set(false));
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(), 2000,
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
            <pre><code>{code}</code></pre>
        </div>
    }
}
```

- [ ] **Step 8: Create `docs/src/layout/component_preview.rs`**

A reusable preview wrapper matching shadcn's `<ComponentPreview>`:
- Tabs bar at top: "Preview" and "Code" tabs
- Preview tab: bordered container with centered content (min-h-[350px])
- Code tab: code block with usage example

```rust
use leptos::prelude::*;

#[component]
pub fn ComponentPreview(
    children: ChildrenFn,
    #[prop(into, optional)] code: Option<String>,
    #[prop(into, optional)] class: Option<String>,
) -> impl IntoView {
    let (tab, set_tab) = signal("preview");

    view! {
        <div class="mt-4">
            <div class="flex items-center gap-2 mb-0">
                <button class="preview-tab"
                    class:active=move || tab.get() == "preview"
                    on:click=move |_| set_tab.set("preview")
                >"Preview"</button>
                {code.is_some().then(|| view! {
                    <button class="preview-tab"
                        class:active=move || tab.get() == "code"
                        on:click=move |_| set_tab.set("code")
                    >"Code"</button>
                })}
            </div>
            <Show when=move || tab.get() == "preview">
                <div class=format!("preview-box {}", class.as_deref().unwrap_or(""))>
                    {children()}
                </div>
            </Show>
            {code.clone().map(|c| view! {
                <Show when=move || tab.get() == "code">
                    <super::code_block::CodeBlock code=c.clone() />
                </Show>
            })}
        </div>
    }
}
```

- [ ] **Step 9: Create `docs/src/layout/page_header.rs`**

Reusable page title + description matching shadcn's h1/description pattern:

```rust
use leptos::prelude::*;

#[component]
pub fn PageHeader(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            <h1 class="scroll-m-24 text-3xl font-semibold tracking-tight">{title}</h1>
            <p class="text-base text-muted-foreground sm:text-balance">{description}</p>
        </div>
    }
}
```

- [ ] **Step 10: Create `docs/src/nav.rs` — navigation data**

Extract the navigation config from `main.rs` into its own module:

```rust
pub struct SidebarSection {
    pub title: &'static str,
    pub items: &'static [(&'static str, &'static str)],
}

pub const PAGE_ORDER: &[(&str, &str)] = &[
    ("Introduction", "/"),
    ("Installation", "/docs/installation"),
    ("Theming", "/docs/theming"),
    ("Accordion", "/docs/components/accordion"),
    ("Alert", "/docs/components/alert"),
    ("Alert Dialog", "/docs/components/alert-dialog"),
    ("Aspect Ratio", "/docs/components/aspect-ratio"),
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

pub const SIDEBAR_SECTIONS: &[SidebarSection] = &[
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
        items: &PAGE_ORDER[3..], // All entries after the Getting Started section
    },
];
```

Note: The `&PAGE_ORDER[3..]` slice won't work in const context. Use a full duplicate list for the Components section items, matching the items from index 3 onward in `PAGE_ORDER`. Or define a helper function.

Simpler approach — just list them explicitly (matching the existing pattern in main.rs). The duplication is acceptable since it's static data.

- [ ] **Step 11: Rewrite `docs/src/main.rs`**

Strip the monolith down to just the router shell. All layout components come from the `layout` module. All nav data from `nav`.

```rust
mod layout;
mod nav;
mod pages;

use layout::*;
use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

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
    let location = leptos_router::hooks::use_location();

    // Close mobile sidebar on route change
    Effect::new(move |_| {
        let _ = location.pathname.get();
        mobile_open.set(false);
    });

    view! {
        <SiteHeader />
        <div class="container-wrapper flex flex-1 flex-col px-2">
            <div class="docs-grid">
                <div class="sidebar-overlay"
                    class:open=move || mobile_open.get()
                    on:click=move |_| mobile_open.set(false)
                />
                <DocsSidebar />
                <div class="h-full w-full" data-slot="docs">
                    <div class="docs-page-layout">
                        <div class="docs-content-wrapper">
                            <div class="docs-content component-page">
                                <Routes fallback=|| view! { <p>"Page not found"</p> }>
                                    <Route path=path!("/") view=pages::home::HomePage />
                                    <Route path=path!("/docs/installation") view=pages::installation::InstallationPage />
                                    <Route path=path!("/docs/theming") view=pages::theming::ThemingPage />
                                    // All component routes...
                                    <Route path=path!("/docs/components/accordion") view=pages::accordion::AccordionPage />
                                    <Route path=path!("/docs/components/alert") view=pages::alert::AlertPage />
                                    <Route path=path!("/docs/components/alert-dialog") view=pages::alert_dialog::AlertDialogPage />
                                    <Route path=path!("/docs/components/aspect-ratio") view=pages::aspect_ratio::AspectRatioPage />
                                    <Route path=path!("/docs/components/avatar") view=pages::avatar::AvatarPage />
                                    <Route path=path!("/docs/components/badge") view=pages::badge::BadgePage />
                                    <Route path=path!("/docs/components/breadcrumb") view=pages::breadcrumb::BreadcrumbPage />
                                    <Route path=path!("/docs/components/button") view=pages::button::ButtonPage />
                                    <Route path=path!("/docs/components/card") view=pages::card::CardPage />
                                    <Route path=path!("/docs/components/checkbox") view=pages::checkbox::CheckboxPage />
                                    <Route path=path!("/docs/components/collapsible") view=pages::collapsible::CollapsiblePage />
                                    <Route path=path!("/docs/components/context-menu") view=pages::context_menu::ContextMenuPage />
                                    <Route path=path!("/docs/components/dialog") view=pages::dialog::DialogPage />
                                    <Route path=path!("/docs/components/drawer") view=pages::drawer::DrawerPage />
                                    <Route path=path!("/docs/components/dropdown-menu") view=pages::dropdown_menu::DropdownMenuPage />
                                    <Route path=path!("/docs/components/form") view=pages::form::FormPage />
                                    <Route path=path!("/docs/components/hover-card") view=pages::hover_card::HoverCardPage />
                                    <Route path=path!("/docs/components/input") view=pages::input::InputPage />
                                    <Route path=path!("/docs/components/input-group") view=pages::input_group::InputGroupPage />
                                    <Route path=path!("/docs/components/kbd") view=pages::kbd::KbdPage />
                                    <Route path=path!("/docs/components/label") view=pages::label::LabelPage />
                                    <Route path=path!("/docs/components/menubar") view=pages::menubar::MenubarPage />
                                    <Route path=path!("/docs/components/navigation-menu") view=pages::navigation_menu::NavigationMenuPage />
                                    <Route path=path!("/docs/components/otp-field") view=pages::otp_field::OtpFieldPage />
                                    <Route path=path!("/docs/components/pagination") view=pages::pagination_page::PaginationPageView />
                                    <Route path=path!("/docs/components/popover") view=pages::popover::PopoverPage />
                                    <Route path=path!("/docs/components/progress") view=pages::progress::ProgressPage />
                                    <Route path=path!("/docs/components/radio-group") view=pages::radio_group::RadioGroupPage />
                                    <Route path=path!("/docs/components/scroll-area") view=pages::scroll_area::ScrollAreaPage />
                                    <Route path=path!("/docs/components/select") view=pages::select::SelectPage />
                                    <Route path=path!("/docs/components/separator") view=pages::separator::SeparatorPage />
                                    <Route path=path!("/docs/components/sheet") view=pages::sheet::SheetPage />
                                    <Route path=path!("/docs/components/skeleton") view=pages::skeleton::SkeletonPage />
                                    <Route path=path!("/docs/components/slider") view=pages::slider::SliderPage />
                                    <Route path=path!("/docs/components/spinner") view=pages::spinner::SpinnerPage />
                                    <Route path=path!("/docs/components/switch") view=pages::switch::SwitchPage />
                                    <Route path=path!("/docs/components/table") view=pages::table::TablePage />
                                    <Route path=path!("/docs/components/tabs") view=pages::tabs::TabsPage />
                                    <Route path=path!("/docs/components/textarea") view=pages::textarea::TextareaPage />
                                    <Route path=path!("/docs/components/toast") view=pages::toast::ToastPage />
                                    <Route path=path!("/docs/components/toggle") view=pages::toggle::TogglePage />
                                    <Route path=path!("/docs/components/toggle-group") view=pages::toggle_group::ToggleGroupPage />
                                    <Route path=path!("/docs/components/tooltip") view=pages::tooltip::TooltipPage />
                                </Routes>
                                <DocsPagination />
                            </div>
                        </div>
                        <TableOfContents />
                    </div>
                </div>
            </div>
        </div>
        <SiteFooter />
    }
}
```

- [ ] **Step 12: Compile and verify**

Run: `cargo check -p rustcn-docs`
Expected: Clean compilation. All layout components render. Existing pages still work.

- [ ] **Step 13: Commit**

```bash
git add docs/src/layout/ docs/src/nav.rs docs/src/main.rs
git commit -m "refactor(docs): extract layout into modular components

Split monolith main.rs into layout/site_header, docs_sidebar,
table_of_contents, docs_pagination, site_footer, code_block,
component_preview, page_header modules. Add nav.rs data module."
```

---

## Task 2: Update CSS to Match shadcn Grid Layout

Replace the current CSS layout classes with shadcn's exact grid system.

**Files:**
- Modify: `docs/style.css`

- [ ] **Step 1: Replace layout CSS**

Replace the `.docs-layout`, `.docs-sidebar`, `.docs-main`, `.docs-toc`, `.site-footer` CSS sections with shadcn-matching grid layout:

```css
/* ===== Layout Grid ===== */
:root {
  --header-height: 3.5rem;
  --sidebar-width: calc(var(--spacing) * 56);
  --top-spacing: 0;
}

@media (min-width: 1024px) {
  :root { --top-spacing: calc(var(--spacing) * 4); }
}

.container-wrapper {
  @apply mx-auto w-full max-w-screen-2xl;
}

.docs-grid {
  @apply min-h-min flex-1 items-start px-0;
}

@media (min-width: 1024px) {
  .docs-grid {
    display: grid;
    grid-template-columns: var(--sidebar-width) minmax(0, 1fr);
  }
}

/* ===== Sidebar ===== */
.docs-sidebar {
  @apply sticky z-30 hidden h-[calc(100svh-10rem)] overscroll-none bg-transparent lg:flex;
  top: calc(var(--header-height) + 0.6rem);
  width: var(--sidebar-width);
  flex-direction: column;
}

.docs-sidebar.open {
  @apply flex fixed inset-0 z-45 bg-background;
  top: var(--header-height);
}

.docs-sidebar-inner {
  @apply overflow-y-auto overflow-x-hidden px-4 pt-6;
}

.sidebar-group { @apply py-2; }
.sidebar-group-label { @apply px-3 py-1.5 text-xs font-medium text-muted-foreground; }
.sidebar-menu { @apply flex flex-col gap-0.5; }

.sidebar-menu-button {
  @apply relative flex h-[30px] w-fit items-center overflow-visible rounded-md border border-transparent px-2 text-[0.8rem] font-medium text-muted-foreground no-underline transition-colors hover:text-foreground;
}
.sidebar-menu-button.active {
  @apply border-accent bg-accent text-foreground;
}

.sidebar-search { @apply px-3 pb-3; }
.sidebar-search input {
  @apply w-full rounded-md border bg-transparent px-3 py-1.5 text-sm placeholder:text-muted-foreground outline-none focus:border-ring focus:ring-1 focus:ring-ring;
}

/* ===== Docs Page Layout (content + TOC) ===== */
.docs-page-layout {
  @apply flex scroll-mt-24 items-stretch pb-8 text-[15px] xl:w-full;
}

.docs-content-wrapper {
  @apply flex min-w-0 flex-1 flex-col;
}

.docs-content {
  @apply mx-auto flex w-full max-w-[40rem] min-w-0 flex-1 flex-col gap-6 px-4 py-6 md:px-0 lg:py-8;
}

/* ===== TOC ===== */
.docs-toc {
  @apply sticky z-30 ml-auto hidden h-[90svh] w-56 flex-col gap-4 overflow-hidden overscroll-none pb-8 xl:flex;
  top: calc(var(--header-height) + 1px);
}

/* ===== Footer ===== */
.site-footer {
  @apply border-t;
}

/* ===== No-scrollbar utility ===== */
.no-scrollbar { scrollbar-width: none; }
.no-scrollbar::-webkit-scrollbar { display: none; }
```

- [ ] **Step 2: Update header CSS**

Replace `.site-header` section:

```css
.site-header {
  @apply sticky top-0 z-50 w-full bg-background;
  height: var(--header-height);
}
```

Remove the old `.site-header-inner`, `.site-header-logo`, `.site-header-nav`, `.site-header-right`, `.theme-toggle`, `.github-link`, `.mobile-menu-btn` classes since the header now uses inline Tailwind utilities.

- [ ] **Step 3: Update component page typography**

Replace `.component-page` heading styles to match shadcn's text sizing:

```css
.component-page h1 {
  @apply scroll-m-24 text-3xl font-semibold tracking-tight;
}
.component-page .description {
  @apply text-base text-muted-foreground sm:text-balance mb-6;
}
.component-page h2 {
  @apply text-xl font-semibold tracking-tight mt-10 mb-4 scroll-mt-24;
}
.component-page h3 {
  @apply text-base font-semibold mt-6 mb-3 scroll-mt-24;
}
```

- [ ] **Step 4: Compile and verify**

Run: `cargo check -p rustcn-docs`
Expected: Clean compilation with updated CSS.

- [ ] **Step 5: Commit**

```bash
git add docs/style.css
git commit -m "style(docs): match shadcn grid layout and typography"
```

---

## Task 3: Refactor Existing Component Pages to Use Shared Layout

Update all 23 existing pages to use `PageHeader` and `ComponentPreview`.

**Files:**
- Modify: all 23 files in `docs/src/pages/*.rs`

- [ ] **Step 1: Refactor button.rs as the template**

Every component page follows this pattern (button.rs as example):

```rust
use leptos::prelude::*;
use rustcn_ui::button::{Button, ButtonVariant, ButtonSize};
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn ButtonPage() -> impl IntoView {
    view! {
        <PageHeader
            title="Button"
            description="Displays a button or a component that looks like a button."
        />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=BUTTON_CODE.to_string()>
            <div class="flex gap-2 flex-wrap items-center">
                <Button>"Default"</Button>
                <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
                <Button variant=ButtonVariant::Outline>"Outline"</Button>
                <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
                <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
                <Button variant=ButtonVariant::Link>"Link"</Button>
            </div>
        </ComponentPreview>

        <h2 id="sizes">"Sizes"</h2>
        <ComponentPreview>
            <div class="flex gap-2 flex-wrap items-center">
                <Button size=ButtonSize::Xs>"Extra Small"</Button>
                <Button size=ButtonSize::Sm>"Small"</Button>
                <Button size=ButtonSize::Default>"Default"</Button>
                <Button size=ButtonSize::Lg>"Large"</Button>
                <Button size=ButtonSize::Icon>"*"</Button>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-button" lang="bash" />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=BUTTON_USAGE />
    }
}

const BUTTON_CODE: &str = r#"view! {
    <Button>"Default"</Button>
    <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
    <Button variant=ButtonVariant::Outline>"Outline"</Button>
}"#;

const BUTTON_USAGE: &str = r#"use rustcn_ui::button::{Button, ButtonVariant, ButtonSize};

view! {
    <Button variant=ButtonVariant::Default>"Click me"</Button>
    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Small"</Button>
    <Button variant=ButtonVariant::Destructive>"Delete"</Button>
}"#;
```

- [ ] **Step 2: Refactor remaining 22 existing pages**

Apply the same pattern to: `accordion.rs`, `alert.rs`, `avatar.rs`, `badge.rs`, `card.rs`, `checkbox.rs`, `dialog.rs`, `input.rs`, `label.rs`, `popover.rs`, `progress.rs`, `select.rs`, `separator.rs`, `skeleton.rs`, `slider.rs`, `switch.rs`, `table.rs`, `tabs.rs`, `textarea.rs`, `toggle.rs`, `tooltip.rs`, `home.rs`.

Each page:
1. Replace raw `<h1>` + `<p class="description">` with `<PageHeader title=".." description=".." />`
2. Wrap `<div class="preview-box">` content with `<ComponentPreview>`
3. Extract code strings to `const` at bottom of file
4. Use `CodeBlock` from `crate::layout` instead of `crate::CodeBlock`

- [ ] **Step 3: Compile and verify**

Run: `cargo check -p rustcn-docs`
Expected: All pages render with updated shared components.

- [ ] **Step 4: Commit**

```bash
git add docs/src/pages/
git commit -m "refactor(docs): use shared PageHeader + ComponentPreview in all pages"
```

---

## Task 4: Add Missing Component Pages (Batch 1 — Simple Components)

Create pages for components that have no interactive state or few props.

**Files:**
- Create: `docs/src/pages/aspect_ratio.rs`
- Create: `docs/src/pages/breadcrumb.rs`
- Create: `docs/src/pages/collapsible.rs`
- Create: `docs/src/pages/kbd.rs`
- Create: `docs/src/pages/input_group.rs`
- Create: `docs/src/pages/spinner.rs`
- Create: `docs/src/pages/form.rs`
- Modify: `docs/src/pages/mod.rs` — add module declarations

- [ ] **Step 1: Create all simple component pages**

Each follows the standard template: `PageHeader` + `ComponentPreview` + `Installation` + `Usage`.

For components where rustcn has the crate but the component is simple HTML-based (like `Kbd`, `Spinner`, `Breadcrumb`), show the component with a basic demo. Use the actual rustcn component imports.

Example for `kbd.rs`:
```rust
use leptos::prelude::*;
use rustcn_ui::kbd::Kbd;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn KbdPage() -> impl IntoView {
    view! {
        <PageHeader title="Kbd" description="Displays a keyboard shortcut." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview>
            <div class="flex gap-2 items-center">
                <Kbd>"Ctrl"</Kbd>
                <Kbd>"K"</Kbd>
            </div>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-kbd" lang="bash" />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE />
    }
}

const USAGE: &str = r#"use rustcn_ui::kbd::Kbd;

view! {
    <Kbd>"Ctrl"</Kbd>
    <Kbd>"K"</Kbd>
}"#;
```

Apply this pattern for all 7 pages. Match the descriptions from shadcn's MDX frontmatter:
- **Aspect Ratio**: "Displays content within a desired ratio."
- **Breadcrumb**: "Displays the path to the current resource using a hierarchy of links."
- **Collapsible**: "An interactive component which expands/collapses a panel."
- **Kbd**: "Displays a keyboard shortcut."
- **Input Group**: "Groups an input with addons and buttons."
- **Spinner**: "Displays a loading spinner animation."
- **Form**: "Building forms with validation."

- [ ] **Step 2: Update `docs/src/pages/mod.rs`**

Add all new module declarations.

- [ ] **Step 3: Add routes to `main.rs`**

Ensure routes for all new pages exist in the `Routes` block.

- [ ] **Step 4: Compile and verify**

Run: `cargo check -p rustcn-docs`

- [ ] **Step 5: Commit**

```bash
git add docs/src/pages/
git commit -m "feat(docs): add pages for aspect-ratio, breadcrumb, collapsible, kbd, input-group, spinner, form"
```

---

## Task 5: Add Missing Component Pages (Batch 2 — Interactive Components)

Create pages for components with interactive demos (dialogs, menus, overlays).

**Files:**
- Create: `docs/src/pages/alert_dialog.rs`
- Create: `docs/src/pages/context_menu.rs`
- Create: `docs/src/pages/drawer.rs`
- Create: `docs/src/pages/dropdown_menu.rs`
- Create: `docs/src/pages/hover_card.rs`
- Create: `docs/src/pages/menubar.rs`
- Create: `docs/src/pages/navigation_menu.rs`
- Create: `docs/src/pages/sheet.rs`
- Create: `docs/src/pages/toast.rs`
- Modify: `docs/src/pages/mod.rs`

- [ ] **Step 1: Create all interactive component pages**

Each page needs a working interactive demo. Use the actual rustcn/leptix component imports. Match shadcn's demo content where possible.

Example structure for `alert_dialog.rs`:
```rust
use leptos::prelude::*;
use rustcn_ui::alert_dialog::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn AlertDialogPage() -> impl IntoView {
    view! {
        <PageHeader
            title="Alert Dialog"
            description="A modal dialog that interrupts the user with important content and expects a response."
        />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview>
            <AlertDialog>
                <AlertDialogTrigger>
                    <Button>"Show Dialog"</Button>
                </AlertDialogTrigger>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
                        <AlertDialogDescription>
                            "This action cannot be undone. This will permanently delete your account and remove your data from our servers."
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                        <AlertDialogAction>"Continue"</AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code="cargo add rustcn-alert-dialog" lang="bash" />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE />
    }
}

const USAGE: &str = r#"use rustcn_ui::alert_dialog::*;

view! {
    <AlertDialog>
        <AlertDialogTrigger>
            <Button>"Open"</Button>
        </AlertDialogTrigger>
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>"Are you sure?"</AlertDialogTitle>
                <AlertDialogDescription>"This action cannot be undone."</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                <AlertDialogAction>"Continue"</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
}"#;
```

Apply same pattern for all 9 components. Match shadcn's exact demo content:
- **Context Menu**: Right-click trigger area, items with shortcuts
- **Drawer**: Bottom drawer with form content
- **Dropdown Menu**: Button trigger, items/checkboxes/radios with sub-menus
- **Hover Card**: Avatar trigger with user card
- **Menubar**: File/Edit/View menus with keyboard shortcuts
- **Navigation Menu**: Getting Started / Components nav with content panels
- **Sheet**: Side panel with form content
- **Toast**: Button that triggers toast notification

- [ ] **Step 2: Update mod.rs and routes**

- [ ] **Step 3: Compile and verify**

Run: `cargo check -p rustcn-docs`

- [ ] **Step 4: Commit**

```bash
git add docs/src/pages/
git commit -m "feat(docs): add interactive component pages (alert-dialog, context-menu, drawer, dropdown-menu, hover-card, menubar, navigation-menu, sheet, toast)"
```

---

## Task 6: Add Missing Component Pages (Batch 3 — Form & Data Components)

**Files:**
- Create: `docs/src/pages/otp_field.rs`
- Create: `docs/src/pages/pagination_page.rs`
- Create: `docs/src/pages/radio_group.rs`
- Create: `docs/src/pages/scroll_area.rs`
- Create: `docs/src/pages/toggle_group.rs`
- Modify: `docs/src/pages/mod.rs`

- [ ] **Step 1: Create all form/data component pages**

Match shadcn descriptions:
- **OTP Field**: "Accessible one-time password component with copy paste functionality."
- **Pagination**: "Pagination with page navigation, next and previous links."
- **Radio Group**: "A set of checkable buttons—known as radio buttons—where no more than one of the buttons can be checked at a time."
- **Scroll Area**: "Augments native scroll functionality for custom, cross-browser styling."
- **Toggle Group**: "A set of two-state buttons that can be toggled on or off."

- [ ] **Step 2: Update mod.rs and routes**

- [ ] **Step 3: Compile and verify**

Run: `cargo check -p rustcn-docs`

- [ ] **Step 4: Commit**

```bash
git add docs/src/pages/
git commit -m "feat(docs): add form/data component pages (otp-field, pagination, radio-group, scroll-area, toggle-group)"
```

---

## Task 7: Add Getting Started Pages (Installation + Theming)

**Files:**
- Create: `docs/src/pages/installation.rs`
- Create: `docs/src/pages/theming.rs`

- [ ] **Step 1: Create `installation.rs`**

Match shadcn's installation page structure. Adapt for Rust/Leptos/Trunk:

```rust
use leptos::prelude::*;
use crate::layout::{PageHeader, CodeBlock};

#[component]
pub fn InstallationPage() -> impl IntoView {
    view! {
        <PageHeader
            title="Installation"
            description="How to install and set up rustcn in your Leptos project."
        />

        <h2 id="create-project">"Create project"</h2>
        <p>"Start by creating a new Leptos project with Trunk:"</p>
        <CodeBlock code="cargo init my-app\ncd my-app\ncargo add leptos --features csr" lang="bash" />

        <h2 id="add-rustcn">"Add rustcn"</h2>
        <p>"Install rustcn-ui with the components you need:"</p>
        <CodeBlock code="cargo add rustcn-ui --features button,card,input" lang="bash" />
        <p>"Or install individual components:"</p>
        <CodeBlock code="cargo add rustcn-button rustcn-card rustcn-input" lang="bash" />

        <h2 id="add-tailwind">"Add Tailwind CSS"</h2>
        <p>"Install Tailwind CSS v4:"</p>
        <CodeBlock code="npm install tailwindcss @tailwindcss/cli" lang="bash" />
        <p>"Create your CSS file with the theme variables. See the Theming page for the full CSS."</p>

        <h2 id="configure-trunk">"Configure Trunk"</h2>
        <p>"Add a Tailwind build hook to your Trunk.toml:"</p>
        <CodeBlock code=TRUNK_CONFIG lang="toml" />

        <h2 id="start-using">"Start using components"</h2>
        <CodeBlock code=USAGE />
    }
}

const TRUNK_CONFIG: &str = r#"[[hooks]]
stage = "pre_build"
command = "sh"
command_arguments = ["-c", "npx @tailwindcss/cli -i style.css -o .tailwind-out.css"]"#;

const USAGE: &str = r#"use leptos::prelude::*;
use rustcn_ui::button::Button;

#[component]
fn App() -> impl IntoView {
    view! {
        <Button>"Click me"</Button>
    }
}"#;
```

- [ ] **Step 2: Create `theming.rs`**

Document the CSS variable system, light/dark mode, and cn-* class architecture:

```rust
use leptos::prelude::*;
use crate::layout::{PageHeader, CodeBlock};

#[component]
pub fn ThemingPage() -> impl IntoView {
    view! {
        <PageHeader
            title="Theming"
            description="Customize the look and feel of your components using CSS variables and the cn-* class system."
        />

        <h2 id="css-variables">"CSS Variables"</h2>
        <p>"rustcn uses CSS variables for theming. Define them in your root CSS file:"</p>
        <CodeBlock code=CSS_VARS lang="css" />

        <h2 id="dark-mode">"Dark Mode"</h2>
        <p>"Dark mode is activated by adding the " <code>"dark"</code> " class to your document element:"</p>
        <CodeBlock code=DARK_MODE lang="css" />

        <h2 id="cn-classes">"Component Classes"</h2>
        <p>"Each component emits " <code>"cn-*"</code> " CSS classes that you style in your theme file. This matches shadcn v4's architecture:"</p>
        <CodeBlock code=CN_CLASSES lang="css" />

        <h2 id="nova-theme">"Nova Theme"</h2>
        <p>"rustcn ships with the Nova theme (ported from shadcn v4). Import it in your CSS:"</p>
        <CodeBlock code=r#"@import "rustcn/styles/nova.css";"# lang="css" />
    }
}

const CSS_VARS: &str = r#":root {
  --background: 0 0% 100%;
  --foreground: 240 10% 3.9%;
  --primary: 240 5.9% 10%;
  --primary-foreground: 0 0% 98%;
  --secondary: 240 4.8% 95.9%;
  --secondary-foreground: 240 5.9% 10%;
  --muted: 240 4.8% 95.9%;
  --muted-foreground: 240 3.8% 46.1%;
  --accent: 240 4.8% 95.9%;
  --accent-foreground: 240 5.9% 10%;
  --destructive: 0 84.2% 60.2%;
  --border: 240 5.9% 90%;
  --input: 240 5.9% 90%;
  --ring: 240 5.9% 10%;
  --radius: 0.5rem;
}"#;

const DARK_MODE: &str = r#".dark {
  --background: 240 10% 3.9%;
  --foreground: 0 0% 98%;
  --primary: 0 0% 98%;
  --primary-foreground: 240 5.9% 10%;
  /* ... other dark mode overrides */
}"#;

const CN_CLASSES: &str = r#"/* Button styling via cn-* classes */
.cn-button {
  @apply rounded-lg border border-transparent text-sm font-medium;
}
.cn-button-variant-default {
  @apply bg-primary text-primary-foreground;
}
.cn-button-variant-outline {
  @apply border-border bg-background hover:bg-muted;
}"#;
```

- [ ] **Step 3: Update mod.rs and routes**

- [ ] **Step 4: Compile and verify**

Run: `cargo check -p rustcn-docs`

- [ ] **Step 5: Commit**

```bash
git add docs/src/pages/installation.rs docs/src/pages/theming.rs docs/src/pages/mod.rs
git commit -m "feat(docs): add installation and theming documentation pages"
```

---

## Task 8: Add Missing cn-* Component Styles to docs CSS

Ensure every component that has a demo page has its `cn-*` styles defined in the docs CSS. The Nova theme file (`styles/nova.css`) has these, but the docs site uses its own subset.

**Files:**
- Modify: `docs/style.css`

- [ ] **Step 1: Audit which cn-* classes are missing**

Cross-reference the existing docs `style.css` cn-* classes against the Nova theme at `/home/shiro/rantai/rustcn/styles/nova.css`. Add any missing classes needed for new component pages.

Components needing cn-* classes added to docs CSS:
- Alert Dialog (overlay, content, header, footer, title, description, action, cancel)
- Sheet (overlay, content, header, footer, title, description, handle)
- Drawer (overlay, content, handle)
- Context Menu / Dropdown Menu / Menubar (content, item, separator, label, shortcut)
- Hover Card (content)
- Navigation Menu (trigger, content, link, viewport, indicator)
- Radio Group (item, indicator)
- Scroll Area (scrollbar, thumb)
- Toast (viewport, root, title, description, action, close)
- Collapsible (content)
- OTP Field (input)
- Pagination (content, item, link)
- Toggle Group (reuses toggle classes)
- Breadcrumb (list, item, link, separator, ellipsis, page)
- Aspect Ratio (root)
- Spinner
- Form (item, label, control, description, message)

- [ ] **Step 2: Copy relevant cn-* classes from nova.css into docs/style.css**

Read `/home/shiro/rantai/rustcn/styles/nova.css` and copy the classes needed for the new component demo pages. These go in the `/* CN-* Component Styles */` section of docs/style.css.

- [ ] **Step 3: Compile and verify**

Run: `cargo check -p rustcn-docs`

- [ ] **Step 4: Commit**

```bash
git add docs/style.css
git commit -m "style(docs): add cn-* classes for all new component demo pages"
```

---

## Task 9: Final Build Verification and Visual QA

**Files:**
- No new files

- [ ] **Step 1: Full workspace check**

Run: `cargo check` (entire workspace)
Expected: Clean compilation.

- [ ] **Step 2: Docs build test**

Run: `cd docs && trunk build`
Expected: Clean build, no Tailwind errors, all routes work.

- [ ] **Step 3: Visual check against shadcn**

Start the docs server (`trunk serve --port 15800`) and verify:
1. Header matches shadcn (logo left, nav center-left, GitHub + theme right)
2. Sidebar matches shadcn (grouped sections, active highlight, gradient fades)
3. Content area matches shadcn (max-w-[40rem], proper spacing)
4. TOC matches shadcn (sticky right sidebar, active heading tracking)
5. Component preview boxes match (min-h-[350px], centered, bordered)
6. Pagination matches (prev/next with labels)
7. Footer matches (centered text with links)
8. All 45 component pages load without errors
9. Dark mode toggles correctly
10. Mobile responsive (sidebar collapses, TOC hidden)

- [ ] **Step 4: Commit final polish**

```bash
git add -A
git commit -m "feat(docs): complete shadcn 1:1 docs parity with all component pages"
```

---

## Summary

| Task | Description | Est. Files |
|------|-------------|-----------|
| 1 | Extract layout components from main.rs | 11 new, 1 modified |
| 2 | Update CSS to match shadcn grid layout | 1 modified |
| 3 | Refactor existing pages to shared components | 23 modified |
| 4 | Add simple component pages (batch 1) | 7 new |
| 5 | Add interactive component pages (batch 2) | 9 new |
| 6 | Add form/data component pages (batch 3) | 5 new |
| 7 | Add installation + theming pages | 2 new |
| 8 | Add missing cn-* CSS styles | 1 modified |
| 9 | Final build verification + visual QA | 0 |

**Total: 34 new files, 26 modified files, 9 tasks**
