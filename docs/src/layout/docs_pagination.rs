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
