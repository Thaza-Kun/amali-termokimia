use std::cell::RefCell;
use std::rc::Rc;

use engine::thermochem::ThermochemSim;
use engine::{Device, Simulation};
use engine::{
    device::stopwatch::Stopwatch as DeviceStopwatch, device::thermometer::MercuryThermometer,
};
use uom::si::f64::{ThermodynamicTemperature, Time};
use uom::si::thermodynamic_temperature::degree_celsius;
use uom::si::time::second;

use crate::experiment::Params;
use crate::experiment::model::CurvePoint;

pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const MAX_CATCH_UP_S: f32 = 0.25;
/// Simulated seconds per wall-clock second.
pub const SPEED: f32 = 4.0;
pub const SAMPLE_INTERVAL_S: f32 = 0.5;

pub fn sim_from_params(params: &Params) -> ThermochemSim {
    use crate::experiment::model::DURATION_S;
    use engine::composition::{
        Container, Controls, Medium, Reaction as CompositionReaction, ReactionId, Solution,
        Species, assemble,
    };

    let params = params.clone().sanitized();
    let preset = params.preset();
    let temperature = ThermodynamicTemperature::new::<degree_celsius>(params.initial_temp_c as f64);
    let (medium, concentrations, id, reactant_a, reactant_b) = match params.reaction {
        0 => (
            Medium::Water,
            [
                (Species::Water, preset.initial_concentration_b),
                (Species::SodiumHydroxide, preset.initial_concentration_a),
            ],
            ReactionId::SodiumHydroxideDissolution,
            Species::SodiumHydroxide,
            Species::Water,
        ),
        1 => (
            Medium::Water,
            [
                (Species::Water, preset.initial_concentration_b),
                (Species::AmmoniumChloride, preset.initial_concentration_a),
            ],
            ReactionId::AmmoniumChlorideDissolution,
            Species::AmmoniumChloride,
            Species::Water,
        ),
        2 => (
            Medium::Aqueous,
            [
                (Species::HydrochloricAcid, preset.initial_concentration_a),
                (Species::SodiumHydroxide, preset.initial_concentration_b),
            ],
            ReactionId::HydrochloricAcidSodiumHydroxide,
            Species::HydrochloricAcid,
            Species::SodiumHydroxide,
        ),
        3 => (
            Medium::Aqueous,
            [
                (Species::SodiumBicarbonate, preset.initial_concentration_a),
                (Species::HydrochloricAcid, preset.initial_concentration_b),
            ],
            ReactionId::SodiumBicarbonateHydrochloricAcid,
            Species::SodiumBicarbonate,
            Species::HydrochloricAcid,
        ),
        _ => unreachable!("preset index is sanitized"),
    };
    let solution = Solution {
        medium,
        volume: preset.volume,
        concentrations,
        heat_capacity: preset.heat_capacity,
    };
    let reaction = CompositionReaction {
        id,
        reactant_a,
        reactant_b,
        molar_enthalpy_of_reaction: preset.molar_enthalpy_of_reaction,
        molar_activation_energy: preset.molar_activation_energy,
    };
    let controls = Controls {
        initial_temperature: temperature,
        surroundings_temperature: temperature,
        duration: Time::new::<second>(DURATION_S),
    };
    let setup = assemble(
        &Container::polystyrene(),
        &solution.scaled(params.concentration_scale as f64),
        &reaction,
        &controls,
    )
    .expect("static presets compose");
    ThermochemSim::new(setup).expect("static presets compose")
}

pub fn read_stopwatch(dev: &Rc<RefCell<DeviceStopwatch>>) -> f32 {
    dev.borrow().reading().get::<second>() as f32
}

#[allow(clippy::too_many_arguments)]
pub fn advance(
    sim: &mut ThermochemSim,
    stopwatch: &Rc<RefCell<DeviceStopwatch>>,
    thermometer: &Rc<RefCell<MercuryThermometer>>,
    exothermic: bool,
    extreme: &Rc<std::cell::Cell<(f32, f32)>>,
    curve: &Rc<RefCell<Vec<CurvePoint>>>,
    next_sample: &Rc<std::cell::Cell<f32>>,
    dt: f32,
    accumulator: &mut f32,
) {
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    *accumulator += dt.min(MAX_CATCH_UP_S);
    let mut steps = 0;
    while *accumulator >= FIXED_DT && steps < 15 {
        sim.step(Time::new::<second>(FIXED_DT as f64));
        let state = sim.state();
        stopwatch.borrow_mut().probe(state.elapsed);
        thermometer.borrow_mut().probe(state.temperature);
        let t = state.elapsed.get::<second>() as f32;
        let temp = state.temperature.get::<degree_celsius>() as f32;
        let (extreme_c, _) = extreme.get();
        let better = if exothermic {
            temp > extreme_c
        } else {
            temp < extreme_c
        };
        if better {
            extreme.set((temp, t));
        }
        if t >= next_sample.get() {
            curve.borrow_mut().push(CurvePoint {
                t_s: t,
                temp_c: temp,
            });
            next_sample.set(t + SAMPLE_INTERVAL_S);
        }
        *accumulator -= FIXED_DT;
        steps += 1;
    }
    if steps == 15 {
        *accumulator = 0.0;
    }
}
