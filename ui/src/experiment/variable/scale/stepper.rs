use crate::experiment::model::{Params, Role, Variable};
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Stepper(
    variable: Variable,
    params: Signal<Params>,
    value: Signal<f64>,
    min: f64,
    max: f64,
    step: f64,
    unit: &'static str,
) -> View {
    let number = |value: f64| format!("{value}");
    view! {
        div(class="stepper") {
            button(
                r#type="button",
                aria-label="Decrease",
                class="btn small",
                disabled=move || params.get_clone().role(variable) == Role::Constant,
                on:click=move |_| {
                    let v = value.get_untracked();
                    let min_c = min;
                    let max_c = max;
                    let step_c = step;
                    let steps = ((v - min_c - step_c) / step_c).round();
                    value.set((min_c + steps * step_c).clamp(min_c, max_c));
                },
            ) { "−" }
            div(class="value-input") {
                input(
                    r#type="number",
                    aria-label=unit,
                    min=number(min),
                    max=number(max),
                    step="any",
                    disabled=move || params.get_clone().role(variable) == Role::Constant,
                    bind:valueAsNumber=value,
                    on:change=move |_| {
                        let v = value.get_untracked();
                        let min_c = min;
                        let max_c = max;
                        let step_c = step;
                        let steps = ((v - min_c) / step_c).round();
                        value.set((min_c + steps * step_c).clamp(min_c, max_c));
                    },
                )
                span(class="unit") { (unit) }
            }
            button(
                r#type="button",
                aria-label="Increase",
                class="btn small",
                disabled=move || params.get_clone().role(variable) == Role::Constant,
                on:click=move |_| {
                    let v = value.get_untracked();
                    let min_c = min;
                    let max_c = max;
                    let step_c = step;
                    let steps = ((v - min_c + step_c) / step_c).round();
                    value.set((min_c + steps * step_c).clamp(min_c, max_c));
                },
            ) { "+" }
        }
    }
}
