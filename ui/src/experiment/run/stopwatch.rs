use crate::animations::format_time;
use engine::Device;
use engine::device::stopwatch::Stopwatch as DeviceStopwatch;
use std::cell::RefCell;
use std::rc::Rc;
use sycamore::prelude::*;
use uom::si::time::second;

#[component(inline_props)]
pub fn StopwatchReadout(stopwatch_dev: Rc<RefCell<DeviceStopwatch>>, tick: Signal<u64>) -> View {
    view! {
        div(class="value") {
            span(class="label") { "Stopwatch" }
            strong {
                (move || {
                    let _ = tick.get();
                    format_time(stopwatch_dev.borrow().reading().get::<second>() as f32)
                })
            }
        }
    }
}
