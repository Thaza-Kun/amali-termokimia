use sycamore::prelude::*;

#[component(inline_props)]
pub fn Calorimeter(filled: ReadSignal<bool>) -> View {
    view! {
        g(class="calorimeter") {
            image(href="assets/calorimeter.svg", x="0", y="0", width="200", height="190")
            image(
                class=move || if filled.get() { "liquid" } else { "liquid is-empty" },
                href="assets/calorimeter-liquid.svg",
                x="0",
                y="0",
                width="200",
                height="190",
            )
        }
    }
}
