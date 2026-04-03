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
        <p>"Dark mode is activated by adding the "<code class="rounded bg-muted px-1.5 py-0.5 text-xs font-mono">"dark"</code>" class to your document element:"</p>
        <CodeBlock code=DARK_MODE lang="css" />

        <h2 id="cn-classes">"Component Classes"</h2>
        <p>"Each component emits "<code class="rounded bg-muted px-1.5 py-0.5 text-xs font-mono">"cn-*"</code>" CSS classes that you style in your theme file. This matches shadcn v4's architecture:"</p>
        <CodeBlock code=CN_CLASSES lang="css" />

        <h2 id="nova-theme">"Nova Theme"</h2>
        <p>"rustcn ships with the Nova theme (ported from shadcn v4). Copy the theme CSS from "<code class="rounded bg-muted px-1.5 py-0.5 text-xs font-mono">"styles/nova.css"</code>" into your project."</p>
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
  --secondary: 240 3.7% 15.9%;
  --secondary-foreground: 0 0% 98%;
  --muted: 240 3.7% 15.9%;
  --muted-foreground: 240 5% 64.9%;
  --accent: 240 3.7% 15.9%;
  --accent-foreground: 0 0% 98%;
  --destructive: 0 62.8% 30.6%;
  --destructive-foreground: 0 0% 98%;
  --border: 240 3.7% 15.9%;
  --input: 240 3.7% 15.9%;
  --ring: 240 4.9% 83.9%;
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
