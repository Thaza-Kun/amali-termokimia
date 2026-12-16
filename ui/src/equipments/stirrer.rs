use sycamore::prelude::*;

#[component]
pub fn Stirrer() -> View {
    view! {
        g(class="stirrer") {
            image(href="assets/stirrer.svg", x="0", y="0", width="200", height="190")
        }
    }
}
