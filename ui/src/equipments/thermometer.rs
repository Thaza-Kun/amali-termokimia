use sycamore::prelude::*;

use crate::animations::mercury_y;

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
