pub mod model;
pub mod variable;
pub mod variables;

pub use model::{CurvePoint, Params, ReactionPreset, Readings};

pub use crate::animations::show_dialog;
use crate::animations::{Frame, Frozen, format_time, sim_from_params};
use crate::equipments::{Calorimeter, Stirrer, Thermometer};
use engine::Device;
use engine::device::stopwatch::Stopwatch as DeviceStopwatch;
use engine::device::thermometer::MercuryThermometer;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::window;

#[component(inline_props)]
pub fn Experiment(
    running: Signal<bool>,
    stop_requested: Signal<bool>,
    readings: Signal<Vec<Readings>>,
    params: Signal<Params>,
) -> View {
    let paused = create_signal(false);
    let frozen = create_signal(None::<Frozen>);
    let tick = create_signal(0u64);
    let temp_c = create_signal(params.get_clone().sanitized().initial_temp_c);
    let stop_dialog = create_node_ref();
    let stirring = create_signal(false);
    let stirred = create_signal(false);

    let initial = params.get_clone().sanitized();
    let stopwatch_dev = Rc::new(RefCell::new(DeviceStopwatch::new()));
    let thermometer_dev = Rc::new(RefCell::new(MercuryThermometer::new()));
    let sim = Rc::new(RefCell::new(sim_from_params(&initial)));
    let extreme = Rc::new(Cell::new((initial.initial_temp_c, 0.0)));
    let exothermic = Rc::new(Cell::new(initial.preset().exothermic()));
    let curve = Rc::new(RefCell::new(Vec::<CurvePoint>::new()));
    let next_sample = Rc::new(Cell::new(0.0f32));
    let accum = Rc::new(Cell::new(0.0f32));
    let last = Rc::new(Cell::new(None::<f64>));

    let frame = Frame {
        running,
        paused,
        stop_requested,
        frozen,
        params,
        tick,
        temp_c,
        sim: Rc::clone(&sim),
        stopwatch_dev: Rc::clone(&stopwatch_dev),
        thermometer_dev: Rc::clone(&thermometer_dev),
        extreme: Rc::clone(&extreme),
        exothermic: Rc::clone(&exothermic),
        curve: Rc::clone(&curve),
        next_sample: Rc::clone(&next_sample),
        accum: Rc::clone(&accum),
        last: Rc::clone(&last),
        previous_running: Rc::new(Cell::new(false)),
        stop_dialog,
        win: window().expect("window"),
        handle: Rc::new(RefCell::new(None)),
        handle_id: Rc::new(Cell::new(None)),
    };
    frame.start();
    on_cleanup({
        let frame = frame.clone();
        move || {
            if let Some(id) = frame.handle_id.take() {
                let _ = frame.win.cancel_animation_frame(id);
            }
            frame.handle.borrow_mut().take();
        }
    });

    let reset_after_stop = {
        let sim = Rc::clone(&sim);
        let stopwatch_dev = Rc::clone(&stopwatch_dev);
        let thermometer_dev = Rc::clone(&thermometer_dev);
        let extreme = Rc::clone(&extreme);
        let exothermic = Rc::clone(&exothermic);
        let curve = Rc::clone(&curve);
        let next_sample = Rc::clone(&next_sample);
        let accum = Rc::clone(&accum);
        let last = Rc::clone(&last);
        move || {
            let params_now = params.get_clone().sanitized();
            frozen.set(None);
            *sim.borrow_mut() = sim_from_params(&params_now);
            *stopwatch_dev.borrow_mut() = DeviceStopwatch::new();
            *thermometer_dev.borrow_mut() = MercuryThermometer::new();
            extreme.set((params_now.initial_temp_c, 0.0));
            exothermic.set(params_now.preset().exothermic());
            curve.borrow_mut().clear();
            next_sample.set(0.0);
            accum.set(0.0);
            last.set(None);
            temp_c.set(params_now.initial_temp_c);
            tick.set(tick.get_untracked() + 1);
            paused.set(false);
            running.set(false);
            stirring.set(false);
            stirred.set(false);
        }
    };
    let reset_after_stop = Rc::new(reset_after_stop);
    let reset_on_submit = Rc::clone(&reset_after_stop);
    let reset_on_close = Rc::clone(&reset_after_stop);
    let on_confirm = move |_| {
        if let Some(run) = frozen.get_clone_untracked() {
            let id = readings.with_untracked(|rows| rows.len()) as u32 + 1;
            if let Some(row) = Readings::new(
                id,
                &params.get_clone(),
                run.extreme_t,
                run.extreme_c,
                run.curve,
            ) {
                readings.update(|rows| rows.push(row));
            }
        }
    };

    let filled = create_memo(move || true);
    create_effect(move || {
        if running.get() && !stirred.get_untracked() {
            stirred.set(true);
            stirring.set(true);
            let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
                stirring.set(false);
            });
            web_sys::window()
                .unwrap()
                .set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 3000)
                .unwrap();
        }
    });

    view! {
        main(class="main") {
            div(class="values") {
                div(class="value") {
                    span(class="label") { "Stopwatch" }
                    strong {
                        (move || {
                            let _ = tick.get();
                            format_time(stopwatch_dev.borrow().reading().get::<uom::si::time::second>() as f32)
                        })
                    }
                }
                div(class="value") {
                    span(class="label") { "Temperature" }
                    strong { (move || format!("{:.1} °C", temp_c.get())) }
                }
            }
            svg(class="apparatus", viewBox="0 0 200 190", "role"="img", aria-label="Calorimeter") {
                Calorimeter(filled=filled)
                Thermometer(temp_c=temp_c)
                g(class=move || {
                    if stirring.get() { "stirrer is-stirring" }
                    else if stirred.get() { "stirrer is-gone" }
                    else { "stirrer" }
                }) {
                    Stirrer {}
                }
            }
            div(class="readouts") {
                span { (move || params.get_clone().preset().name) }
                span {
                    (move || format!(
                        "Concentration: {:.2}×",
                        params.get_clone().sanitized().concentration_scale,
                    ))
                }
            }
        }
        dialog(
            r#ref=stop_dialog,
            class="stop-dialog",
            aria-labelledby="stop-title",
            on:close=move |_| reset_on_close(),
        ) {
            h1(id="stop-title") { "Reading" }
            div(class="values") {
                div(class="value") {
                    span(class="label") { "Stopwatch" }
                    strong {
                        (move || {
                            frozen
                                .get_clone()
                                .map_or("00:00.00".to_string(), |run| format_time(run.time_s))
                        })
                    }
                }
                div(class="value") {
                    span(class="label") {
                        (move || {
                            frozen
                                .get_clone()
                                .map_or("Peak", |run| if run.exothermic { "Peak" } else { "Lowest" })
                        })
                    }
                    strong {
                        (move || {
                            frozen
                                .get_clone()
                                .map_or("—".to_string(), |run| format!("{:.1} °C", run.extreme_c))
                        })
                    }
                }
            }
            p(class="delta") {
                (move || {
                    frozen.get_clone().map_or(String::new(), |run| {
                        format!("Temperature change: {:+.1} °C", run.extreme_c - params.get_clone().sanitized().initial_temp_c)
                    })
                })
            }
            (move || {
                frozen
                    .get_clone()
                    .is_some_and(|run| run.extreme_t <= 0.01)
                    .then(|| {
                        view! {
                            p(class="warning") { "No temperature change recorded." }
                        }
                    })
            })
            form(method="dialog", class="actions", on:submit=move |_| reset_on_submit()) {
                button { "Discard" }
                button(
                    disabled=move || frozen.get_clone().is_none_or(|run| run.extreme_t <= 0.01),
                    on:click=on_confirm,
                ) { "Confirm" }
            }
        }
    }
}
