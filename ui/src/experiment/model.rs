//! Thermochemistry experiment model.
//!
//! The reaction descriptors are tuned to the `engine::thermochem` solver: the
//! Arrhenius prefactor is an apparent SI value chosen so each reaction runs for
//! tens of seconds instead of instantly.

use serde::{Deserialize, Serialize};

pub const MIN_TEMP_C: f32 = 10.0;
pub const MAX_TEMP_C: f32 = 40.0;
pub const DEFAULT_TEMP_C: f32 = 28.0;
pub const TEMP_STEP_C: f32 = 0.5;
pub const MIN_CONC_SCALE: f32 = 0.5;
pub const MAX_CONC_SCALE: f32 = 2.0;
pub const CONC_STEP: f32 = 0.05;
pub const DURATION_S: f64 = 180.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReactionPreset {
    pub name: &'static str,
    pub equation: &'static str,
    /// Negative = exothermic.
    pub enthalpy_j_per_mol: f64,
    /// Apparent second-order prefactor, SI m^3/(mol*s).
    pub arrhenius_prefactor: f64,
    pub activation_energy_j_per_mol: f64,
    pub heat_transfer_w_per_k: f64,
    pub thermal_mass_j_per_k: f64,
    pub volume_l: f64,
    pub conc_a_mol_per_l: f64,
    pub conc_b_mol_per_l: f64,
}

impl ReactionPreset {
    pub fn presets() -> [ReactionPreset; 4] {
        [
            ReactionPreset {
                name: "NaOH(s) + H2O",
                equation: "dissolution",
                enthalpy_j_per_mol: -44_517.0,
                arrhenius_prefactor: 23.336,
                activation_energy_j_per_mol: 43_300.0,
                heat_transfer_w_per_k: 0.060,
                thermal_mass_j_per_k: 418.0,
                volume_l: 0.1,
                conc_a_mol_per_l: 1.25,
                conc_b_mol_per_l: 55.5,
            },
            ReactionPreset {
                name: "NH4Cl(s) + H2O",
                equation: "dissolution",
                enthalpy_j_per_mol: 14_800.0,
                arrhenius_prefactor: 0.000_288_05,
                activation_energy_j_per_mol: 15_000.0,
                heat_transfer_w_per_k: 0.060,
                thermal_mass_j_per_k: 418.0,
                volume_l: 0.1,
                conc_a_mol_per_l: 0.935,
                conc_b_mol_per_l: 55.5,
            },
            ReactionPreset {
                name: "HCl + NaOH",
                equation: "neutralisation",
                enthalpy_j_per_mol: -57_300.0,
                arrhenius_prefactor: 17.349,
                activation_energy_j_per_mol: 25_000.0,
                heat_transfer_w_per_k: 0.060,
                thermal_mass_j_per_k: 418.0,
                volume_l: 0.1,
                conc_a_mol_per_l: 0.05,
                conc_b_mol_per_l: 0.05,
            },
            ReactionPreset {
                name: "NaHCO3 + HCl",
                equation: "acid-carbonate",
                enthalpy_j_per_mol: 26_500.0,
                arrhenius_prefactor: 0.197_92,
                activation_energy_j_per_mol: 20_000.0,
                heat_transfer_w_per_k: 0.038,
                thermal_mass_j_per_k: 209.0,
                volume_l: 0.05,
                conc_a_mol_per_l: 0.595,
                conc_b_mol_per_l: 0.1,
            },
        ]
    }

    pub fn exothermic(self) -> bool {
        self.enthalpy_j_per_mol < 0.0
    }

    /// Moles of limiting reagent before the concentration scale is applied.
    pub fn limiting_moles(self) -> f64 {
        self.conc_a_mol_per_l.min(self.conc_b_mol_per_l) * self.volume_l
    }
}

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
            initial_temp_c: DEFAULT_TEMP_C,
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

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub t_s: f32,
    pub temp_c: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Readings {
    pub id: u32,
    pub reaction: String,
    pub equation: String,
    pub initial_temp_c: f32,
    pub extreme_temp_c: f32,
    pub delta_temp_c: f32,
    pub time_s: f32,
    pub curve: Vec<CurvePoint>,
}

impl Readings {
    /// `time_s` and `extreme_temp_c` are the time and temperature of the run's
    /// hottest (exothermic) or coldest (endothermic) point.
    pub fn new(
        id: u32,
        params: &Params,
        time_s: f32,
        extreme_temp_c: f32,
        curve: Vec<CurvePoint>,
    ) -> Option<Self> {
        let params = params.clone().sanitized();
        if !time_s.is_finite() || time_s <= 0.01 || !extreme_temp_c.is_finite() {
            return None;
        }
        let preset = params.preset();
        Some(Self {
            id,
            reaction: preset.name.to_string(),
            equation: preset.equation.to_string(),
            initial_temp_c: params.initial_temp_c,
            extreme_temp_c,
            delta_temp_c: extreme_temp_c - params.initial_temp_c,
            time_s,
            curve,
        })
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
    fn readings_reject_a_run_without_time() {
        let params = Params::default();
        assert!(Readings::new(1, &params, 0.0, 30.0, Vec::new()).is_none());
        assert!(Readings::new(1, &params, 1.0, 30.0, Vec::new()).is_some());
    }
}
