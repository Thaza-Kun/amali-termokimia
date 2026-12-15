use sycamore::prelude::*;

#[component]
pub fn Stirrer() -> View {
    view! {
        g(class="stirrer") {
            line(x1="126", y1="38", x2="126", y2="132")
            line(x1="119", y1="38", x2="133", y2="38")
            circle(cx="126", cy="137", r="6")
        }
    }
}
