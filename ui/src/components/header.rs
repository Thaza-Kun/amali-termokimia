use sycamore::prelude::*;

#[component]
pub fn Header() -> View {
    view! {
        header(class="topbar") {
            h1 { "Makmal Termokimia" }
            button(class="lang", aria-label="Language") { "🌐" }
        }
    }
}
