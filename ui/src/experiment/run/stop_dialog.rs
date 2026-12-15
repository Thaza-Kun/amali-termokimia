use crate::animations::{Frozen, format_time};
use crate::experiment::Readings;
use crate::experiment::model::Params;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn StopDialog(
    stop_dialog: NodeRef,
    frozen: Signal<Option<Frozen>>,
    params: Signal<Params>,
    readings: Signal<Vec<Readings>>,
    on_confirm: impl Fn() + 'static,
    reset_on_close: impl Fn() + 'static,
    reset_on_submit: impl Fn() + 'static,
) -> View {
    view! {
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
                    on:click=move |_| on_confirm(),
                ) { "Confirm" }
            }
        }
    }
}
