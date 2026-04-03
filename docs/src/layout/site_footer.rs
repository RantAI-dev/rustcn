use leptos::prelude::*;

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="site-footer-inner">
                <p>"Built by " <a href="https://rantai.dev" target="_blank">"RantAI"</a> ". The source code is available on " <a href="https://github.com/RantAI-dev/rustcn" target="_blank">"GitHub"</a> "."</p>
            </div>
        </footer>
    }
}
