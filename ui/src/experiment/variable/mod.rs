pub mod concentration;
pub mod reaction;
pub mod scale;
pub mod temperature;

use crate::experiment::model::{Params, Role, Variable};
use sycamore::prelude::*;

fn role_section(variable: Variable, params: Signal<Params>) -> View {
    view! {
        button(
            r#type="button",
            "aria-pressed"=move || {
                if params.get_clone().role(variable) == Role::Manipulated {
                    "true"
                } else {
                    "false"
                }
            },
            class="role-toggle",
            on:click=move |_| {
                let mut value = params.get_clone();
                let role = match value.role(variable) {
                    Role::Constant => Role::Manipulated,
                    Role::Manipulated => Role::Constant,
                };
                value.set_role(variable, role);
                params.set(value);
            },
        ) {
            span {
                (move || match params.get_clone().role(variable) {
                    Role::Constant => "Constant",
                    Role::Manipulated => "Manipulated",
                })
            }
            span(class="switch", aria-hidden="true")
        }
    }
}

#[component(inline_props)]
pub fn VariableModal(
    dialog_ref: NodeRef,
    title_id: &'static str,
    title: &'static str,
    variable: Variable,
    params: Signal<Params>,
    children: View,
) -> View {
    view! {
        dialog(r#ref=dialog_ref, class="variable-dialog", aria-labelledby=title_id) {
            div(class="modal-header") {
                h2(id=title_id) { (title) }
                (role_section(variable, params))
            }
            form(method="dialog", class="picker") { (children) }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::experiment::model::{Params, ReactionPreset};

    #[test]
    fn reaction_presets_cover_both_directions() {
        let presets = ReactionPreset::presets();
        assert_eq!(presets.len(), 4);
        assert!(presets.iter().any(|p| p.exothermic()));
        assert!(presets.iter().any(|p| !p.exothermic()));
    }

    #[test]
    fn defaults_are_manipulated_reaction_only() {
        let params = Params::default();
        assert!(params.preset().exothermic());
        assert_eq!(params.concentration_scale, 1.0);
    }
}
