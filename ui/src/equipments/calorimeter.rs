use sycamore::prelude::*;

#[component(inline_props)]
pub fn Calorimeter(filled: ReadSignal<bool>) -> View {
    view! {
        g(class="calorimeter") {
            path(
                class="glass",
                d="M58 78 L58 146 Q58 160 72 160 L128 160 Q142 160 142 146 L142 78",
            )
            line(class="rim", x1="54", y1="78", x2="146", y2="78")
            path(
                class=move || if filled.get() { "liquid" } else { "liquid is-empty" },
                d="M62 104 L62 145 Q62 156 74 156 L126 156 Q138 156 138 145 L138 104 Z",
            )
        }
    }
}
