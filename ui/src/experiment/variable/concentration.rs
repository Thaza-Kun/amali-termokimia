use crate::experiment::model::{CONC_STEP, MAX_CONC_SCALE, MIN_CONC_SCALE, Params, Variable};
use crate::experiment::variable::scale::Scale;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Concentration(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    let value = create_signal(params.get_clone().sanitized().concentration_scale as f64);

    view! {
        Scale(
            dialog_ref=dialog_ref,
            title_id="concentration-title",
            title="Concentration",
            variable=Variable::Concentration,
            params=params,
            value=value,
            min=MIN_CONC_SCALE as f64,
            max=MAX_CONC_SCALE as f64,
            step=CONC_STEP as f64,
            unit="×",
            decimals=2,
        )
    }
}
