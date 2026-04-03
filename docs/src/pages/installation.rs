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
        <CodeBlock code=CREATE_PROJECT lang="bash" />

        <h2 id="add-rustcn">"Add rustcn"</h2>
        <p>"Install rustcn-ui with the components you need:"</p>
        <CodeBlock code="cargo add rustcn-ui --features button,card,input" lang="bash" />
        <p>"Or install individual components:"</p>
        <CodeBlock code="cargo add rustcn-button rustcn-card rustcn-input" lang="bash" />

        <h2 id="add-tailwind">"Add Tailwind CSS"</h2>
        <p>"Install Tailwind CSS v4:"</p>
        <CodeBlock code="npm install tailwindcss @tailwindcss/cli" lang="bash" />
        <p>"Create your CSS file with the theme variables. See the " <a href="/docs/theming" class="underline">"Theming"</a> " page for the full CSS."</p>

        <h2 id="configure-trunk">"Configure Trunk"</h2>
        <p>"Add a Tailwind build hook to your Trunk.toml:"</p>
        <CodeBlock code=TRUNK_CONFIG lang="toml" />

        <h2 id="start-using">"Start using components"</h2>
        <CodeBlock code=USAGE />
    }
}

const CREATE_PROJECT: &str = "cargo init my-app\ncd my-app\ncargo add leptos --features csr";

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
