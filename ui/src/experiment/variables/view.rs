use crate::experiment::model::Params;
use crate::experiment::variables::VariableListItem;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn VariablesView(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    view! {
        dialog(r#ref=dialog_ref, class="variables-dialog", aria-labelledby="variables-title") {
            h1(id="variables-title") { "Variables" }
            VariableListItem(params=params)
            form(method="dialog") { button { "Close" } }
        }
    }
}
