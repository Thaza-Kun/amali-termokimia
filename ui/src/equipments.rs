use sycamore::prelude::*;

use crate::animations::mercury_y;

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

#[derive(Props)]
pub struct ThermometerProps {
    pub temp_c: Signal<f32>,
}

#[component]
pub fn Thermometer(props: ThermometerProps) -> View {
    let scale = move || {
        let top = mercury_y(props.temp_c.get());
        (top, 146.0 - top)
    };
    view! {
        g(class="thermometer") {
            line(class="stem", x1="100", y1="36", x2="100", y2="140")
            circle(class="bulb", cx="100", cy="146", r="6")
            rect(
                class="mercury",
                x="98.4",
                y=move || format!("{:.1}", scale().0),
                width="3.2",
                height=move || format!("{:.1}", scale().1),
                rx="1.6",
            )
        }
    }
}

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
