use uom::si::f64::{AmountOfSubstance, HeatCapacity, MolarConcentration, MolarEnergy, Volume};
use uom::si::heat_capacity::joule_per_kelvin;
use uom::si::molar_concentration::mole_per_liter;
use uom::si::molar_energy::joule_per_mole;
use uom::si::volume::liter;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReactionPreset {
    pub name: &'static str,
    pub equation: &'static str,
    /// Negative = exothermic.
    pub molar_enthalpy_of_reaction: MolarEnergy,
    pub molar_activation_energy: MolarEnergy,
    pub heat_capacity: HeatCapacity,
    pub volume: Volume,
    pub initial_concentration_a: MolarConcentration,
    pub initial_concentration_b: MolarConcentration,
}

impl ReactionPreset {
    pub fn presets() -> [ReactionPreset; 4] {
        [
            ReactionPreset {
                name: "NaOH(s) + H2O",
                equation: "dissolution",
                molar_enthalpy_of_reaction: MolarEnergy::new::<joule_per_mole>(-44_517.0),
                molar_activation_energy: MolarEnergy::new::<joule_per_mole>(43_300.0),
                heat_capacity: HeatCapacity::new::<joule_per_kelvin>(418.0),
                volume: Volume::new::<liter>(0.1),
                initial_concentration_a: MolarConcentration::new::<mole_per_liter>(1.25),
                initial_concentration_b: MolarConcentration::new::<mole_per_liter>(55.5),
            },
            ReactionPreset {
                name: "NH4Cl(s) + H2O",
                equation: "dissolution",
                molar_enthalpy_of_reaction: MolarEnergy::new::<joule_per_mole>(14_800.0),
                molar_activation_energy: MolarEnergy::new::<joule_per_mole>(15_000.0),
                heat_capacity: HeatCapacity::new::<joule_per_kelvin>(418.0),
                volume: Volume::new::<liter>(0.1),
                initial_concentration_a: MolarConcentration::new::<mole_per_liter>(0.935),
                initial_concentration_b: MolarConcentration::new::<mole_per_liter>(55.5),
            },
            ReactionPreset {
                name: "HCl + NaOH",
                equation: "neutralisation",
                molar_enthalpy_of_reaction: MolarEnergy::new::<joule_per_mole>(-57_300.0),
                molar_activation_energy: MolarEnergy::new::<joule_per_mole>(25_000.0),
                heat_capacity: HeatCapacity::new::<joule_per_kelvin>(418.0),
                volume: Volume::new::<liter>(0.1),
                initial_concentration_a: MolarConcentration::new::<mole_per_liter>(0.05),
                initial_concentration_b: MolarConcentration::new::<mole_per_liter>(0.05),
            },
            ReactionPreset {
                name: "NaHCO3 + HCl",
                equation: "acid-carbonate",
                molar_enthalpy_of_reaction: MolarEnergy::new::<joule_per_mole>(26_500.0),
                molar_activation_energy: MolarEnergy::new::<joule_per_mole>(20_000.0),
                heat_capacity: HeatCapacity::new::<joule_per_kelvin>(209.0),
                volume: Volume::new::<liter>(0.05),
                initial_concentration_a: MolarConcentration::new::<mole_per_liter>(0.595),
                initial_concentration_b: MolarConcentration::new::<mole_per_liter>(0.1),
            },
        ]
    }

    pub fn exothermic(self) -> bool {
        self.molar_enthalpy_of_reaction < MolarEnergy::new::<joule_per_mole>(0.0)
    }

    /// Amount of limiting reagent before the concentration scale is applied.
    pub fn limiting_amount(self) -> AmountOfSubstance {
        let concentration = if self.initial_concentration_a < self.initial_concentration_b {
            self.initial_concentration_a
        } else {
            self.initial_concentration_b
        };
        concentration * self.volume
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaction_presets_cover_both_directions() {
        let presets = ReactionPreset::presets();
        assert_eq!(presets.len(), 4);
        assert!(presets.iter().any(|p| p.exothermic()));
        assert!(presets.iter().any(|p| !p.exothermic()));
    }
}
