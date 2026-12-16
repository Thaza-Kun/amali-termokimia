use crate::experiment::model::{Params, Role, Variable};
use crate::experiment::variable::VariableModal;
use crate::experiment::variable::scale::ruler::Ruler;
use crate::experiment::variable::scale::stepper::Stepper;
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
    let marker_x =
        move || ((value.get() - min) / (max - min) * RULER_WIDTH).clamp(0.0, RULER_WIDTH);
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

    let on_dec = move |_| value.set(snap_value(value.get_untracked() - step, min, max, step));
    let on_inc = move |_| value.set(snap_value(value.get_untracked() + step, min, max, step));
    let on_save = move |_| value.set(snap_value(value.get_untracked(), min, max, step));

    view! {
        VariableModal(dialog_ref=dialog_ref, title_id=title_id, title=title, variable=variable, params=params,
            children=view! {
                div(class="variable-tool") {
                    Ruler(tick_path=tick_path, divisions=divisions, major_ticks=major_ticks, min=min, step=step, decimals=decimals, marker_x=marker_x, unit=unit, value=value)
                    input(class="ruler-input", r#type="range", aria-label=title, min=format!("{min}"), max=format!("{max}"), step=format!("{step}"),
                        disabled=move || params.get_clone().role(variable) == Role::Constant, bind:valueAsNumber=value)
                }
                Stepper(variable=variable, params=params, value=value, min=min, max=max, step=step, unit=unit, on_dec=on_dec, on_inc=on_inc, on_save=on_save)
            },
        )
    }
}
