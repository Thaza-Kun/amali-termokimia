use crate::components::header::Header;
use crate::experiment::variables::VariablesView;
use crate::experiment::{Experiment, Params, Readings, show_dialog};
use crate::views::results::ResultsView;
use sycamore::prelude::*;

use labstage::{Card, CardData, DropEvent, DropZone, Stage};

#[derive(Clone, Copy)]
enum Phase {
    Setup,
    Experiment,
}

impl Phase {
    pub fn next(self) -> Self {
        match self {
            Phase::Setup => Phase::Experiment,
            Phase::Experiment => Phase::Experiment,
        }
    }
}

fn svg_image(svg: &str) -> String {
    format!(
        "data:image/svg+xml,{}",
        svg.replace('#', "%23")
            .replace('<', "%3C")
            .replace('>', "%3E")
            .replace(' ', "%20")
    )
}

#[component(inline_props)]
pub fn SetupPage(phase: Signal<Phase>) -> View {
    use crate::equipments::{Calorimeter, Stirrer, Thermometer};

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Equipment {
        Calorimeter,
        Thermometer,
        Stirrer,
    }

    impl Equipment {
        const ALL: [Equipment; 3] = [
            Equipment::Calorimeter,
            Equipment::Thermometer,
            Equipment::Stirrer,
        ];

        pub fn zone_id(self) -> &'static str {
            match self {
                Equipment::Calorimeter => "Calorimeter",
                Equipment::Thermometer => "Thermometer",
                Equipment::Stirrer => "Stirrer",
            }
        }

        pub fn label(self) -> &'static str {
            match self {
                Equipment::Calorimeter => "Calorimeter",
                Equipment::Thermometer => "Thermometer",
                Equipment::Stirrer => "Stirrer",
            }
        }

        pub fn image(self) -> String {
            let svg = match self {
                Equipment::Calorimeter => {
                    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='50 70 100 96'><path d='M58 78 L58 146 Q58 160 72 160 L128 160 Q142 160 142 146 L142 78' fill='none' stroke='#8d99ae' stroke-width='4'/><line x1='54' y1='78' x2='146' y2='78' stroke='#edf2f4' stroke-width='3'/><path d='M62 104 L62 145 Q62 156 74 156 L126 156 Q138 156 138 145 L138 104 Z' fill='#7fb7e8'/></svg>"
                }
                Equipment::Thermometer => {
                    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='88 30 24 122'><line x1='100' y1='36' x2='100' y2='140' stroke='#8d99ae' stroke-width='5' stroke-linecap='round'/><circle cx='100' cy='146' r='6' fill='#c9d3e6' stroke='#edf2f4' stroke-width='2'/><line x1='100' y1='80' x2='100' y2='140' stroke='#e86c00' stroke-width='3' stroke-linecap='round'/></svg>"
                }
                Equipment::Stirrer => {
                    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='115 32 22 116'><line x1='126' y1='38' x2='126' y2='132' stroke='#8d99ae' stroke-width='4' stroke-linecap='round'/><line x1='119' y1='38' x2='133' y2='38' stroke='#edf2f4' stroke-width='4' stroke-linecap='round'/><circle cx='126' cy='137' r='6' fill='none' stroke='#8d99ae' stroke-width='3'/></svg>"
                }
            };
            svg_image(svg)
        }
    }

    #[derive(Clone, PartialEq)]
    struct EquipmentLocation {
        equipment: Equipment,
    }

    fn part_class(placed: Signal<Vec<Equipment>>, equipment: Equipment) -> &'static str {
        if placed.with(|placed| placed.contains(&equipment)) {
            "part is-placed"
        } else {
            "part"
        }
    }

    let placed = create_signal(Vec::<Equipment>::new());
    let zones = create_signal(
        Equipment::ALL
            .iter()
            .map(|&eq| DropZone {
                id: eq.zone_id().into(),
                label: eq.label().into(),
                location: EquipmentLocation { equipment: eq },
            })
            .collect::<Vec<_>>(),
    );
    let cards = create_signal(
        Equipment::ALL
            .iter()
            .map(|&eq| Card {
                id: eq.zone_id().into(),
                data: CardData {
                    name: eq.label().into(),
                    image: eq.image(),
                    description: "".into(),
                },
                user_data: eq,
                disabled: false,
            })
            .collect::<Vec<_>>(),
    );
    let backdrop = view! {
        svg(class="apparatus", viewBox="0 0 200 190", "role"="img", aria-label="Calorimeter") {
            g(class=move || part_class(placed, Equipment::Calorimeter)) {
                Calorimeter {}
            }
            g(class=move || part_class(placed, Equipment::Thermometer)) {
                Thermometer(temp_c=create_signal(28.0))
            }
            g(class=move || part_class(placed, Equipment::Stirrer)) {
                Stirrer {}
            }
        }
    };
    let on_drop = Box::new(move |ev: DropEvent<Equipment, EquipmentLocation>| {
        if ev.card != ev.location.equipment {
            return false;
        }
        placed.update(|placed| placed.push(ev.card));
        cards.update(|cards| cards.retain(|card| card.id != ev.card_id));
        if cards.with(Vec::is_empty) {
            phase.set(phase.get_untracked().next());
        }
        true
    });
    view! {
        div(class="shell") {
            Header {}
            main(class="main") {
                Stage(cards=*cards, zones=*zones, backdrop=backdrop, on_drop=on_drop)
            }
        }
    }
}

#[component]
pub fn ExperimentPage() -> View {
    let running = create_signal(false);
    let stop_requested = create_signal(false);
    let readings = create_signal(Vec::<Readings>::new());
    let params = create_signal(Params::default());
    let dialog_ref = create_node_ref();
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
                            show_dialog(dialog_ref);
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
                    button(
                        on:click=move |_| {
                            if running.get_untracked() {
                                stop_requested.set(true);
                            } else {
                                running.set(true);
                            }
                        },
                    ) { (if running.get() { "Stop" } else { "Start" }) }
                }
            }
        }
        VariablesView(dialog_ref=dialog_ref, params=params)
        ResultsView(dialog_ref=results_dialog, readings=readings)
    }
}

#[component]
pub fn Skeleton() -> View {
    let phase = create_signal(Phase::Setup);
    view! {
        style { (include_str!("styles.css")) }
        (match phase.get() {
            Phase::Setup => view! { SetupPage(phase=phase) },
            Phase::Experiment => ExperimentPage(),
        })
    }
}
