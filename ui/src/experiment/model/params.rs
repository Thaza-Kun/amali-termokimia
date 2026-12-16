use serde::{Deserialize, Serialize};

use crate::experiment::model::{
    CONC_STEP, MAX_CONC_SCALE, MAX_TEMP_C, MIN_CONC_SCALE, MIN_TEMP_C, ReactionPreset, TEMP_STEP_C,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Role {
    #[default]
    Constant,
    Manipulated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variable {
    Reaction,
    Temperature,
    Concentration,
}

impl Variable {
    pub const ORDER: [Variable; 3] = [
        Variable::Reaction,
        Variable::Temperature,
        Variable::Concentration,
    ];
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

fn snap(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let steps = ((finite_or(value, min) - min) / step).round();
    (min + steps * step).clamp(min, max)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub version: u32,
    pub reaction: usize,
    pub initial_temp_c: f32,
    pub concentration_scale: f32,
    pub reaction_role: Role,
    pub temperature_role: Role,
    pub concentration_role: Role,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            version: 1,
            reaction: 0,
            initial_temp_c: crate::experiment::model::DEFAULT_TEMP_C,
            concentration_scale: 1.0,
            reaction_role: Role::Manipulated,
            temperature_role: Role::Constant,
            concentration_role: Role::Constant,
        }
    }
}

impl Params {
    pub fn sanitized(mut self) -> Self {
        self.reaction = self.reaction.min(ReactionPreset::presets().len() - 1);
        self.initial_temp_c = snap(self.initial_temp_c, MIN_TEMP_C, MAX_TEMP_C, TEMP_STEP_C);
        self.concentration_scale = snap(
            self.concentration_scale,
            MIN_CONC_SCALE,
            MAX_CONC_SCALE,
            CONC_STEP,
        );
        self
    }

    pub fn preset(&self) -> ReactionPreset {
        ReactionPreset::presets()[self.clone().sanitized().reaction]
    }

    pub fn role(&self, variable: Variable) -> Role {
        match variable {
            Variable::Reaction => self.reaction_role,
            Variable::Temperature => self.temperature_role,
            Variable::Concentration => self.concentration_role,
        }
    }

    pub fn set_role(&mut self, variable: Variable, role: Role) {
        match variable {
            Variable::Reaction => self.reaction_role = role,
            Variable::Temperature => self.temperature_role = role,
            Variable::Concentration => self.concentration_role = role,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_snap_into_instrument_ranges() {
        let params = Params {
            reaction: 99,
            initial_temp_c: 100.0,
            concentration_scale: 0.1,
            ..Params::default()
        }
        .sanitized();
        assert_eq!(params.reaction, 3);
        assert_eq!(params.initial_temp_c, MAX_TEMP_C);
        assert_eq!(params.concentration_scale, MIN_CONC_SCALE);
    }

    #[test]
    fn defaults_are_manipulated_reaction_only() {
        let params = Params::default();
        assert!(params.preset().exothermic());
        assert_eq!(params.concentration_scale, 1.0);
    }
}
