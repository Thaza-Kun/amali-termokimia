use crate::animations::show_dialog;
use crate::experiment::Readings;
use crate::views::results::chart::chart;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn ResultsView(dialog_ref: NodeRef, readings: Signal<Vec<Readings>>) -> View {
    let analysis_ref = create_node_ref();
    let selected = create_signal(None::<Readings>);

    view! {
        dialog(r#ref=dialog_ref, class="results-dialog", aria-labelledby="results-title") {
            h1(id="results-title") { "Results" }
            div(class="table-wrap") {
                table {
                    thead {
                        tr {
                            th { "Trial" }
                            th { "Reaction" }
                            th { "Initial (°C)" }
                            th { "Extreme (°C)" }
                            th { "ΔT (°C)" }
                            th { "Extreme at (s)" }
                        }
                    }
                    tbody {
                        Indexed(
                            list=readings,
                            view=|row: Readings| {
                                view! {
                                    tr {
                                        td { (row.id.to_string()) }
                                        td { (row.reaction) }
                                        td { (format!("{:.1}", row.initial_temp_c)) }
                                        td { (format!("{:.1}", row.extreme_temp_c)) }
                                        td { (format!("{:+.1}", row.delta_temp_c)) }
                                        td { (format!("{:.1}", row.time_s)) }
                                    }
                                }
                            },
                        )
                    }
                }
            }
            div(class="dialog-actions") {
                button(
                    disabled=move || readings.with(Vec::is_empty),
                    on:click=move |_| {
                        selected.set(readings.with(|rows| rows.last().cloned()));
                        show_dialog(analysis_ref);
                    },
                ) { "Analysis" }
                form(method="dialog") { button { "Close" } }
            }
        }
        dialog(r#ref=analysis_ref, class="analysis-dialog", aria-labelledby="analysis-title") {
            h1(id="analysis-title") { "Analysis" }
            (move || {
                selected.get_clone().map_or_else(
                    || view! { p { "No reading yet." } },
                    chart,
                )
            })
            form(method="dialog") { button { "Close" } }
        }
    }
}
