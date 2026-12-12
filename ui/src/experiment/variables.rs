use crate::experiment::model::{Params, Role, Variable};
use crate::experiment::{
    show_dialog,
    variable::{concentration::Concentration, reaction::Reaction, temperature::Temperature},
};
use sycamore::prelude::*;

fn role_label(role: Role) -> &'static str {
    match role {
        Role::Constant => "Constant",
        Role::Manipulated => "Manipulated",
    }
}

#[component(inline_props)]
fn VariableListItem(params: Signal<Params>) -> View {
    let reaction_dialog = create_node_ref();
    let temperature_dialog = create_node_ref();
    let concentration_dialog = create_node_ref();

    view! {
        ul(class="variable-list", "role"="list") {
            li {
                button("aria-haspopup"="dialog", on:click=move |_| show_dialog(reaction_dialog)) {
                    span { "Reaction" }
                    span { (move || params.get_clone().preset().name) }
                    span { (move || role_label(params.get_clone().role(Variable::Reaction))) }
                }
            }
            li {
                button("aria-haspopup"="dialog", on:click=move |_| show_dialog(temperature_dialog)) {
                    span { "Initial Temperature" }
                    span { (move || format!("{:.1} °C", params.get_clone().sanitized().initial_temp_c)) }
                    span { (move || role_label(params.get_clone().role(Variable::Temperature))) }
                }
            }
            li {
                button("aria-haspopup"="dialog", on:click=move |_| show_dialog(concentration_dialog)) {
                    span { "Concentration" }
                    span { (move || format!("{:.2}×", params.get_clone().sanitized().concentration_scale)) }
                    span { (move || role_label(params.get_clone().role(Variable::Concentration))) }
                }
            }
        }
        Reaction(dialog_ref=reaction_dialog, params=params)
        Temperature(dialog_ref=temperature_dialog, params=params)
        Concentration(dialog_ref=concentration_dialog, params=params)
    }
}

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
