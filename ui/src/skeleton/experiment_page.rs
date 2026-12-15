use crate::components::header::Header;
use crate::experiment::{Experiment, Params, Readings, show_dialog};
use crate::views::results::ResultsView;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn ExperimentPage(phase: Signal<crate::skeleton::Phase>, params: Signal<Params>) -> View {
    let running = create_signal(false);
    let stop_requested = create_signal(false);
    let readings = create_signal(Vec::<Readings>::new());
    let results_dialog = create_node_ref();

    view! {
        div(class="shell") {
            Header {}
            Experiment(
                running=running,
                stop_requested=stop_requested,
                readings=readings,
                params=params,
            )
            footer(class="bottom") {
                div(class="actions") {
                    button(
                        on:click=move |_| {
                            stop_requested.set(false);
                            running.set(false);
                            phase.set(crate::skeleton::Phase::Setup);
                        },
                    ) { "⚙ Setup" }
                    button(
                        disabled=move || readings.with(Vec::is_empty),
                        on:click=move |_| show_dialog(results_dialog),
                    ) { "Results" }
                    button(
                        on:click=move |_| {
                            stop_requested.set(false);
                            running.set(false);
                            readings.set(Vec::new());
                            params.set(Params::default());
                        },
                    ) { "Reset" }
                }
                div(class="primary") {
                    (if running.get() {
                        view! { button(class="run", on:click=move |_| stop_requested.set(true)) { "Stop" } }
                    } else {
                        view! { button(class="run", on:click=move |_| running.set(true)) { "Run" } }
                    })
                }
            }
            ResultsView(dialog_ref=results_dialog, readings=readings)
        }
    }
}
