use crate::equipments::{Calorimeter, Stirrer, Thermometer};
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Apparatus(
    filled: ReadSignal<bool>,
    temp_c: Signal<f32>,
    stirring: Signal<bool>,
    stirred: Signal<bool>,
) -> View {
    view! {
        svg(class="apparatus", viewBox="0 0 200 190", "role"="img", aria-label="Calorimeter") {
            Calorimeter(filled=filled)
            Thermometer(temp_c=temp_c)
            g(class=move || {
                if stirring.get() { "stirrer is-stirring" }
                else if stirred.get() { "stirrer is-gone" }
                else { "stirrer" }
            }) {
                Stirrer {}
            }
        }
    }
}
