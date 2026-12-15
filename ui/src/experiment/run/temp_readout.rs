use sycamore::prelude::*;

#[component(inline_props)]
pub fn TemperatureReadout(temp_c: Signal<f32>) -> View {
    view! {
        div(class="value") {
            span(class="label") { "Temperature" }
            strong { (move || format!("{:.1} °C", temp_c.get())) }
        }
    }
}
