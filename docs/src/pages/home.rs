use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="home-hero">
            <h1>"Build your component library"</h1>
            <p class="description" style="font-size:1.125rem;max-width:32rem;margin:0 auto">
                "Beautifully designed components built on "
                <a href="https://leptix.rantai.dev" target="_blank" style="font-weight:600;text-decoration:underline;text-underline-offset:4px">"Leptix"</a>
                " primitives for Leptos. A 1:1 port of shadcn/ui for Rust."
            </p>
            <div class="home-cta">
                <a href="/docs/components/button" class="home-btn-primary">"Get Started"</a>
                <a href="https://github.com/RantAI-dev/rustcn" target="_blank" class="home-btn-outline">"GitHub"</a>
            </div>
        </div>

        <div class="home-features">
            <div class="home-feature-card">
                <h3>"Accessible"</h3>
                <p>"Built on Leptix (Radix UI port). WAI-ARIA compliant with keyboard navigation and screen reader support."</p>
            </div>
            <div class="home-feature-card">
                <h3>"Customizable"</h3>
                <p>"Uses Tailwind CSS and CSS variables. Choose a theme, tweak the variables, make it yours."</p>
            </div>
            <div class="home-feature-card">
                <h3>"Open Source"</h3>
                <p>"Copy-paste or install as a crate. Use the components as a starting point and customize to your needs."</p>
            </div>
            <div class="home-feature-card">
                <h3>"Rust Native"</h3>
                <p>"Type-safe variants with TwClass/TwVariant. Full Leptos 0.8 integration with signals and reactivity."</p>
            </div>
        </div>

        <div style="max-width:32rem;margin:3rem auto 0;text-align:center">
            <h2 id="installation" style="margin-bottom:0.5rem">"Get Started"</h2>
            <p>"Add the crate to your Leptos project."</p>
            <div class="install-block">
                <span><span class="prompt">"$"</span>" cargo add rustcn-ui"</span>
            </div>
            <p style="margin-top:1rem">"Or pick individual components:"</p>
            <div class="install-block">
                <span><span class="prompt">"$"</span>" cargo add rustcn-button rustcn-card rustcn-dialog"</span>
            </div>
        </div>
    }
}
