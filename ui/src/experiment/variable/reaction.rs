use crate::experiment::model::{Params, ReactionPreset, Role, Variable};
use crate::experiment::variable::VariableModal;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Reaction(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    let presets = ReactionPreset::presets();
    let indices: Vec<usize> = (0..presets.len()).collect();

    view! {
        VariableModal(
            dialog_ref=dialog_ref,
            title_id="reaction-title",
            title="Reaction",
            variable=Variable::Reaction,
            params=params,
            children=view! {
                fieldset(class="reaction-options") {
                    Indexed(list=indices, view=move |index: usize| {
                        let preset = presets[index];
                        view! {
                            div(class="choice") {
                                input(
                                    r#type="radio",
                                    name="reaction",
                                    id=format!("reaction-{index}"),
                                    checked=move || params.get_clone().reaction == index,
                                    disabled=move || params.get_clone().role(Variable::Reaction) == Role::Constant,
                                    on:change=move |_| {
                                        let mut value = params.get_clone();
                                        value.reaction = index;
                                        params.set(value);
                                    },
                                )
                                label(r#for=format!("reaction-{index}")) {
                                    strong { (preset.name) }
                                    span(class="equation") {
                                        (format!(
                                            "{} · {}",
                                            preset.equation,
                                            if preset.exothermic() { "exothermic" } else { "endothermic" },
                                        ))
                                    }
                                }
                            }
                        }
                    })
                }
                button(class="select") { "Select" }
            },
        )
    }
}
