use crate::experiment::model::{Params, Role, Variable};
use crate::experiment::variable::VariableModal;
use crate::experiment::variable::scale::{RULER_WIDTH, snap_value, ticks};
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Scale(
    dialog_ref: NodeRef,
    title_id: &'static str,
    title: &'static str,
    variable: Variable,
    params: Signal<Params>,
    value: Signal<f64>,
    min: f64,
    max: f64,
    step: f64,
    unit: &'static str,
    decimals: usize,
) -> View {
    let (tick_path, divisions) = ticks(min, max, step);
    let marker_x = move || {
        let fraction = (value.get() - min) / (max - min);
        (fraction * RULER_WIDTH).clamp(0.0, RULER_WIDTH)
    };
    let major_ticks: Vec<usize> = (0..=divisions).step_by(10).collect();

    create_effect(move || {
        let snapped = snap_value(value.get(), min, max, step);
        if value.get_untracked() != snapped {
            value.set(snapped);
        }
        let mut next = params.get_clone_untracked();
        match variable {
            Variable::Temperature => next.initial_temp_c = snapped as f32,
            Variable::Concentration => next.concentration_scale = snapped as f32,
            Variable::Reaction => {}
        }
        if params.get_clone_untracked() != next {
            params.set(next);
        }
    });

    let number = |value: f64| format!("{value}");

    view! {
        VariableModal(
            dialog_ref=dialog_ref,
            title_id=title_id,
            title=title,
            variable=variable,
            params=params,
            children=view! {
                div(class="variable-tool") {
                    svg(viewBox="0 0 320 80", class="ruler-svg", "aria-hidden"="true") {
                        rect(class="ruler-track", x="0", y="38", width="320", height="14", rx="4")
                        path(class="ruler-ticks", d=tick_path)
                        Indexed(list=major_ticks, view=move |tick| {
                            let x = tick as f64 * RULER_WIDTH / divisions as f64;
                            let label = format!("{:.*}", decimals, min + tick as f64 * step);
                            view! {
                                text(class="ruler-label", x=x.to_string(), y="9", "text-anchor"="middle") {
                                    (label)
                                }
                            }
                        })
                        line(
                            class="ruler-marker",
                            x1=move || marker_x().to_string(),
                            y1="4",
                            x2=move || marker_x().to_string(),
                            y2="56",
                        )
                        polygon(
                            class="ruler-arrow",
                            points=move || {
                                let x = marker_x();
                                format!("{x:.2},4 {:.2},12 {:.2},12", x - 7.0, x + 7.0)
                            },
                        )
                        text(
                            class="ruler-value",
                            x=move || marker_x().clamp(20.0, 300.0).to_string(),
                            y="74",
                            "text-anchor"="middle",
                        ) { (move || format!("{:.*} {unit}", decimals, value.get())) }
                    }
                    input(
                        class="ruler-input",
                        r#type="range",
                        aria-label=title,
                        min=number(min),
                        max=number(max),
                        step=number(step),
                        disabled=move || params.get_clone().role(variable) == Role::Constant,
                        bind:valueAsNumber=value,
                    )
                }
                div(class="stepper") {
                    button(
                        r#type="button",
                        aria-label="Decrease",
                        class="btn small",
                        disabled=move || params.get_clone().role(variable) == Role::Constant,
                        on:click=move |_| value.set(snap_value(value.get_untracked() - step, min, max, step)),
                    ) { "−" }
                    div(class="value-input") {
                        input(
                            r#type="number",
                            aria-label=title,
                            min=number(min),
                            max=number(max),
                            step="any",
                            disabled=move || params.get_clone().role(variable) == Role::Constant,
                            bind:valueAsNumber=value,
                            on:change=move |_| value.set(snap_value(value.get_untracked(), min, max, step)),
                        )
                        span(class="unit") { (unit) }
                    }
                    button(
                        r#type="button",
                        aria-label="Increase",
                        class="btn small",
                        disabled=move || params.get_clone().role(variable) == Role::Constant,
                        on:click=move |_| value.set(snap_value(value.get_untracked() + step, min, max, step)),
                    ) { "+" }
                }
                div(class="btn-row") {
                    button(
                        class="btn primary",
                        on:click=move |_| value.set(snap_value(value.get_untracked(), min, max, step)),
                    ) { "Save" }
                }
            },
        )
    }
}
