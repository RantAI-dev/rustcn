use leptos::prelude::*;
use rustcn_ui::otp_field::*;
use crate::layout::{PageHeader, ComponentPreview, CodeBlock};

#[component]
pub fn OtpFieldPage() -> impl IntoView {
    view! {
        <PageHeader title="Input OTP" description="Accessible one-time password component with copy paste functionality." />

        <h2 id="preview">"Preview"</h2>
        <ComponentPreview code=PREVIEW_CODE>
            <InputOTP max_length=6>
                <InputOTPGroup>
                    <InputOTPSlot />
                    <InputOTPSlot />
                    <InputOTPSlot />
                </InputOTPGroup>
                <InputOTPSeparator />
                <InputOTPGroup>
                    <InputOTPSlot />
                    <InputOTPSlot />
                    <InputOTPSlot />
                </InputOTPGroup>
            </InputOTP>
        </ComponentPreview>

        <h2 id="installation">"Installation"</h2>
        <CodeBlock code=INSTALL_CODE lang="bash".to_string() />

        <h2 id="usage">"Usage"</h2>
        <CodeBlock code=USAGE_CODE />
    }
}

const PREVIEW_CODE: &str = r#"<InputOTP max_length=6>
    <InputOTPGroup>
        <InputOTPSlot />
        <InputOTPSlot />
        <InputOTPSlot />
    </InputOTPGroup>
    <InputOTPSeparator />
    <InputOTPGroup>
        <InputOTPSlot />
        <InputOTPSlot />
        <InputOTPSlot />
    </InputOTPGroup>
</InputOTP>"#;

const INSTALL_CODE: &str = "cargo add rustcn-otp-field";

const USAGE_CODE: &str = r#"use rustcn_ui::otp_field::*;

view! {
    <InputOTP max_length=6>
        <InputOTPGroup>
            <InputOTPSlot />
            <InputOTPSlot />
            <InputOTPSlot />
        </InputOTPGroup>
        <InputOTPSeparator />
        <InputOTPGroup>
            <InputOTPSlot />
            <InputOTPSlot />
            <InputOTPSlot />
        </InputOTPGroup>
    </InputOTP>
}"#;
