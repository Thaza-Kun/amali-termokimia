use crate::experiment::model::{Params, Role, Variable};
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Stepper<F, G, H>(
    variable: Variable,
    params: Signal<Params>,
    value: Signal<f64>,
    min: f64,
    max: f64,
    step: f64,
    unit: &'static str,
    on_dec: F,
    on_inc: G,
    on_save: H,
) -> View
where
    F: Fn(web_sys::MouseEvent) + 'static,
    G: Fn(web_sys::MouseEvent) + 'static,
    H: Fn(web_sys::MouseEvent) + 'static,
{
    let number = |v: f64| format!("{v}");
    view! {
        div(class="stepper") {
            button(r#type="button", aria-label="Decrease", class="btn small",
                disabled=move || params.get_clone().role(variable) == Role::Constant, on:click=on_dec) { "−" }
            div(class="value-input") {
                input(r#type="number", aria-label=unit, min=number(min), max=number(max), step="any",
                    disabled=move || params.get_clone().role(variable) == Role::Constant,
                    bind:valueAsNumber=value,
                    on:change=move |_| {
                        let v = value.get_untracked();
                        let steps = ((v - min) / step).round();
                        value.set((min + steps * step).clamp(min, max));
                    })
                span(class="unit") { (unit) }
            }
            button(r#type="button", aria-label="Increase", class="btn small",
                disabled=move || params.get_clone().role(variable) == Role::Constant, on:click=on_inc) { "+" }
        }
        div(class="btn-row") {
            button(class="btn primary", on:click=on_save) { "Save" }
        }
    }
}
