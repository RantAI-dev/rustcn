use leptos::prelude::*;
use rustcn_ui::toast::*;
use rustcn_ui::button::Button;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn ToastPage() -> impl IntoView {
    let (show_toast, set_show_toast) = signal(false);

    view! {
        <PageHeader title="Toast" description="A succinct message that is displayed temporarily." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <ToastProvider>
                <Button on:click=move |_| set_show_toast.set(true)>"Show Toast"</Button>
                <Toast open=show_toast on_open_change=Callback::new(move |open: bool| set_show_toast.set(open))>
                    <ToastTitle>"Scheduled: Catch up"</ToastTitle>
                    <ToastDescription>"Friday, February 10, 2025 at 5:57 PM"</ToastDescription>
                    <ToastClose>
                        <Button variant=rustcn_ui::button::ButtonVariant::Outline size=rustcn_ui::button::ButtonSize::Sm>"Dismiss"</Button>
                    </ToastClose>
                </Toast>
                <ToastViewport />
            </ToastProvider>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"let (show_toast, set_show_toast) = signal(false);

view! {
    <ToastProvider>
        <Button on:click=move |_| set_show_toast.set(true)>"Show Toast"</Button>
        <Toast open=show_toast on_open_change=Callback::new(move |open| set_show_toast.set(open))>
            <ToastTitle>"Scheduled: Catch up"</ToastTitle>
            <ToastDescription>"Friday, February 10, 2025"</ToastDescription>
            <ToastClose><Button>"Dismiss"</Button></ToastClose>
        </Toast>
        <ToastViewport />
    </ToastProvider>
}"#;

const INSTALL_CODE: &str = "cargo add rustcn-toast rustcn-button";

const USAGE_CODE: &str = r#"use rustcn_ui::toast::*;
use rustcn_ui::button::Button;

let (show, set_show) = signal(false);

view! {
    <ToastProvider>
        <Button on:click=move |_| set_show.set(true)>"Notify"</Button>
        <Toast open=show on_open_change=Callback::new(move |open| set_show.set(open))>
            <ToastTitle>"Title"</ToastTitle>
            <ToastDescription>"Description"</ToastDescription>
        </Toast>
        <ToastViewport />
    </ToastProvider>
}"#;
