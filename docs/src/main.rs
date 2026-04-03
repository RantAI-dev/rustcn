mod layout;
mod nav;
mod pages;

use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::hooks::use_location;
use leptos_router::path;

// Re-export layout components so page modules can use `crate::CodeBlock` etc.
pub use layout::CodeBlock;
pub use layout::ComponentPreview;
pub use layout::PageHeader;

use layout::{
    DocsPagination, DocsSidebar, SiteFooter, SiteHeader, TableOfContents,
};

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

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
                        // Home
                        <Route path=path!("/") view=pages::home::HomePage />

                        // Getting Started
                        <Route path=path!("/docs/installation") view=pages::installation::InstallationPage />
                        <Route path=path!("/docs/theming") view=pages::theming::ThemingPage />

                        // Components with pages
                        <Route path=path!("/docs/components/accordion") view=pages::accordion::AccordionPage />
                        <Route path=path!("/docs/components/alert") view=pages::alert::AlertPage />
                        <Route path=path!("/docs/components/avatar") view=pages::avatar::AvatarPage />
                        <Route path=path!("/docs/components/badge") view=pages::badge::BadgePage />
                        <Route path=path!("/docs/components/button") view=pages::button::ButtonPage />
                        <Route path=path!("/docs/components/card") view=pages::card::CardPage />
                        <Route path=path!("/docs/components/checkbox") view=pages::checkbox::CheckboxPage />
                        <Route path=path!("/docs/components/dialog") view=pages::dialog::DialogPage />
                        <Route path=path!("/docs/components/input") view=pages::input::InputPage />
                        <Route path=path!("/docs/components/label") view=pages::label::LabelPage />
                        <Route path=path!("/docs/components/popover") view=pages::popover::PopoverPage />
                        <Route path=path!("/docs/components/progress") view=pages::progress::ProgressPage />
                        <Route path=path!("/docs/components/select") view=pages::select::SelectPage />
                        <Route path=path!("/docs/components/separator") view=pages::separator::SeparatorPage />
                        <Route path=path!("/docs/components/skeleton") view=pages::skeleton::SkeletonPage />
                        <Route path=path!("/docs/components/slider") view=pages::slider::SliderPage />
                        <Route path=path!("/docs/components/switch") view=pages::switch::SwitchPage />
                        <Route path=path!("/docs/components/table") view=pages::table::TablePage />
                        <Route path=path!("/docs/components/tabs") view=pages::tabs::TabsPage />
                        <Route path=path!("/docs/components/textarea") view=pages::textarea::TextareaPage />
                        <Route path=path!("/docs/components/toggle") view=pages::toggle::TogglePage />
                        <Route path=path!("/docs/components/tooltip") view=pages::tooltip::TooltipPage />

                        // Components with placeholder pages
                        <Route path=path!("/docs/components/alert-dialog") view=pages::alert_dialog::AlertDialogPage />
                        <Route path=path!("/docs/components/aspect-ratio") view=ComingSoon />
                        <Route path=path!("/docs/components/breadcrumb") view=ComingSoon />
                        <Route path=path!("/docs/components/collapsible") view=ComingSoon />
                        <Route path=path!("/docs/components/context-menu") view=pages::context_menu::ContextMenuPage />
                        <Route path=path!("/docs/components/drawer") view=pages::drawer::DrawerPage />
                        <Route path=path!("/docs/components/dropdown-menu") view=pages::dropdown_menu::DropdownMenuPage />
                        <Route path=path!("/docs/components/form") view=ComingSoon />
                        <Route path=path!("/docs/components/hover-card") view=pages::hover_card::HoverCardPage />
                        <Route path=path!("/docs/components/input-group") view=ComingSoon />
                        <Route path=path!("/docs/components/kbd") view=ComingSoon />
                        <Route path=path!("/docs/components/menubar") view=pages::menubar::MenubarPage />
                        <Route path=path!("/docs/components/navigation-menu") view=pages::navigation_menu::NavigationMenuPage />
                        <Route path=path!("/docs/components/otp-field") view=pages::otp_field::OtpFieldPage />
                        <Route path=path!("/docs/components/pagination") view=pages::pagination_page::PaginationPageView />
                        <Route path=path!("/docs/components/password-toggle") view=ComingSoon />
                        <Route path=path!("/docs/components/radio-group") view=pages::radio_group::RadioGroupPage />
                        <Route path=path!("/docs/components/scroll-area") view=pages::scroll_area::ScrollAreaPage />
                        <Route path=path!("/docs/components/sheet") view=pages::sheet::SheetPage />
                        <Route path=path!("/docs/components/spinner") view=ComingSoon />
                        <Route path=path!("/docs/components/toast") view=pages::toast::ToastPage />
                        <Route path=path!("/docs/components/toggle-group") view=pages::toggle_group::ToggleGroupPage />
                        <Route path=path!("/docs/components/visually-hidden") view=ComingSoon />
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
// Placeholder for pages not yet implemented
// ---------------------------------------------------------------------------

#[component]
fn ComingSoon() -> impl IntoView {
    view! { <p>"Coming soon"</p> }
}
