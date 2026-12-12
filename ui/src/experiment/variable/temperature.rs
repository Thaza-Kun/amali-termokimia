use crate::experiment::model::{MAX_TEMP_C, MIN_TEMP_C, Params, TEMP_STEP_C, Variable};
use crate::experiment::variable::scale::Scale;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Temperature(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    let value = create_signal(params.get_clone().sanitized().initial_temp_c as f64);

    view! {
        Scale(
            dialog_ref=dialog_ref,
            title_id="temperature-title",
            title="Initial Temperature",
            variable=Variable::Temperature,
            params=params,
            value=value,
            min=MIN_TEMP_C as f64,
            max=MAX_TEMP_C as f64,
            step=TEMP_STEP_C as f64,
            unit="°C",
            decimals=1,
        )
    }
}
