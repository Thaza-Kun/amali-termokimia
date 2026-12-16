use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use engine::Simulation;
use engine::{
    device::stopwatch::Stopwatch as DeviceStopwatch, device::thermometer::MercuryThermometer,
    thermochem::ThermochemSim,
};
use sycamore::prelude::*;
use uom::si::f64::Time;
use uom::si::thermodynamic_temperature::degree_celsius;
use uom::si::time::second;
use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::HtmlDialogElement;

use crate::experiment::Params;
use crate::experiment::model::CurvePoint;

pub mod sim;

pub use sim::{
    FIXED_DT, MAX_CATCH_UP_S, SAMPLE_INTERVAL_S, SPEED, advance, read_stopwatch, sim_from_params,
};

#[derive(Clone)]
pub struct Frozen {
    pub time_s: f32,
    pub extreme_c: f32,
    pub extreme_t: f32,
    pub exothermic: bool,
    pub curve: Vec<CurvePoint>,
}

type FrameHandle = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

#[derive(Clone)]
pub struct Frame {
    pub running: Signal<bool>,
    pub paused: Signal<bool>,
    pub stop_requested: Signal<bool>,
    pub frozen: Signal<Option<Frozen>>,
    pub params: Signal<Params>,
    pub tick: Signal<u64>,
    pub temp_c: Signal<f32>,
    pub sim: Rc<RefCell<ThermochemSim>>,
    pub stopwatch_dev: Rc<RefCell<DeviceStopwatch>>,
    pub thermometer_dev: Rc<RefCell<MercuryThermometer>>,
    pub extreme: Rc<Cell<(f32, f32)>>,
    pub exothermic: Rc<Cell<bool>>,
    pub curve: Rc<RefCell<Vec<CurvePoint>>>,
    pub next_sample: Rc<Cell<f32>>,
    pub accum: Rc<Cell<f32>>,
    pub last: Rc<Cell<Option<f64>>>,
    pub previous_running: Rc<Cell<bool>>,
    pub stop_dialog: NodeRef,
    pub win: web_sys::Window,
    pub handle: FrameHandle,
    pub handle_id: Rc<Cell<Option<i32>>>,
}

impl Frame {
    fn step(&self, now: f64) {
        let is_running = self.running.get_untracked();
        if is_running != self.previous_running.get() {
            self.previous_running.set(is_running);
            self.last.set(None);
            if is_running {
                self.start_run();
            }
        }
        if is_running && !self.paused.get_untracked() && self.stop_requested.get_untracked() {
            self.stop_requested.set(false);
            self.paused.set(true);
            self.freeze();
        }
        if is_running && !self.paused.get_untracked() {
            if let Some(prev) = self.last.replace(Some(now)) {
                let mut sim = self.sim.borrow_mut();
                let mut accum = self.accum.get();
                advance(
                    &mut sim,
                    &self.stopwatch_dev,
                    &self.thermometer_dev,
                    self.exothermic.get(),
                    &self.extreme,
                    &self.curve,
                    &self.next_sample,
                    (((now - prev) / 1000.0) as f32) * SPEED,
                    &mut accum,
                );
                self.accum.set(accum);
                if sim.is_done() {
                    self.stop_requested.set(true);
                }
            }
            self.temp_c.set(
                self.sim
                    .borrow()
                    .state()
                    .temperature
                    .get::<degree_celsius>() as f32,
            );
            self.tick.set(self.tick.get_untracked() + 1);
        }
    }

    fn start_run(&self) {
        let params = self.params.get_clone().sanitized();
        let preset = params.preset();
        *self.sim.borrow_mut() = sim_from_params(&params);
        *self.stopwatch_dev.borrow_mut() = DeviceStopwatch::new();
        *self.thermometer_dev.borrow_mut() = MercuryThermometer::new();
        self.extreme.set((params.initial_temp_c, 0.0));
        self.exothermic.set(preset.exothermic());
        self.curve.borrow_mut().clear();
        self.next_sample.set(0.0);
        self.accum.set(0.0);
        self.temp_c.set(params.initial_temp_c);
    }

    fn freeze(&self) {
        let time_s = read_stopwatch(&self.stopwatch_dev);
        let (extreme_c, extreme_t) = self.extreme.get();
        self.frozen.set(Some(Frozen {
            time_s,
            extreme_c,
            extreme_t,
            exothermic: self.exothermic.get(),
            curve: self.curve.borrow().clone(),
        }));
        show_dialog(self.stop_dialog);
    }

    fn schedule(&self) {
        if let Some(cb) = self.handle.borrow().as_ref() {
            self.handle_id.set(
                self.win
                    .request_animation_frame(cb.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    pub fn start(&self) {
        let this = self.clone();
        *self.handle.borrow_mut() = Some(Closure::wrap(Box::new(move |now: f64| {
            this.step(now);
            this.schedule();
        }) as Box<dyn FnMut(f64)>));
        self.schedule();
    }
}

pub fn show_dialog(dialog_ref: NodeRef) {
    if let Some(node) = dialog_ref.try_get() {
        let dialog: &HtmlDialogElement = node.unchecked_ref();
        let _ = dialog.show_modal();
    }
}

pub fn format_time(seconds: f32) -> String {
    let hundredths = (seconds * 100.0).round().max(0.0) as u32;
    format!(
        "{:02}:{:02}.{:02}",
        hundredths / 6000,
        (hundredths / 100) % 60,
        hundredths % 100
    )
}

/// Temperature to thermometer pixel position in the 200x190 apparatus viewBox.
/// Spans 0–70 °C so peaks above the 40 °C control limit still move the mercury.
pub fn mercury_y(temp_c: f32) -> f32 {
    let clamped = temp_c.clamp(0.0, 70.0);
    140.0 - clamped / 70.0 * 102.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiment::model::Params;

    fn extreme(reaction: usize) -> (f32, f32) {
        let params = Params {
            reaction,
            ..Params::default()
        }
        .sanitized();
        let exothermic = params.preset().exothermic();
        let mut sim = sim_from_params(&params);
        let mut best = params.initial_temp_c;
        let mut best_t = 0.0;
        while !sim.is_done() {
            sim.step(Time::new::<second>(FIXED_DT as f64));
            let state = sim.state();
            let temp = state.temperature.get::<degree_celsius>() as f32;
            let t = state.elapsed.get::<second>() as f32;
            if (exothermic && temp > best) || (!exothermic && temp < best) {
                best = temp;
                best_t = t;
            }
        }
        (best, best_t)
    }

    #[test]
    fn every_preset_changes_temperature_in_its_own_direction() {
        let (naoh, naoh_t) = extreme(0);
        assert!(naoh > 38.0 && naoh_t > 1.0, "NaOH peak {naoh} at {naoh_t}");
        let (nh4cl, _) = extreme(1);
        assert!(nh4cl < 27.0, "NH4Cl low {nh4cl}");
        let (neutralisation, _) = extreme(2);
        assert!(neutralisation > 28.0, "HCl+NaOH peak {neutralisation}");
        let (fizz, _) = extreme(3);
        assert!(fizz < 28.0, "NaHCO3 low {fizz}");
    }

    #[test]
    fn mercury_rises_with_temperature_and_stays_in_the_stem() {
        assert!(mercury_y(40.0) < mercury_y(20.0));
        assert_eq!(mercury_y(-5.0), mercury_y(0.0));
        assert_eq!(mercury_y(100.0), mercury_y(70.0));
        assert!((36.0..=140.0).contains(&mercury_y(70.0)));
        assert!((36.0..=140.0).contains(&mercury_y(0.0)));
    }
}
