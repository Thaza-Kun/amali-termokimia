pub mod dnd;
pub mod elements;
pub mod equipment;
pub mod experiment_page;
pub mod piece;
pub mod setup;

pub use piece::Piece;

use crate::experiment::Params;
use crate::skeleton::experiment_page::ExperimentPage;
use crate::skeleton::setup::SetupPage;
use labstage::Card;
use sycamore::prelude::*;

#[component]
pub fn Skeleton() -> View {
    let phase = create_signal(Phase::Setup);
    let params = create_signal(Params::default());
    let placed = create_signal(Vec::<Piece>::new());
    let calorimeter = create_signal(Vec::<crate::skeleton::elements::Element>::new());
    let poured = create_signal(false);
    let cards: Signal<Vec<Card<Piece>>> = create_signal(Vec::new());
    view! {
        style { (include_str!("styles.css")) }
        (match phase.get() {
            Phase::Setup => view! {
                SetupPage(
                    phase=phase,
                    params=params,
                    placed=placed,
                    cards=cards,
                    calorimeter=calorimeter,
                    poured=poured,
                )
            },
            Phase::Experiment => view! { ExperimentPage(phase=phase, params=params) },
        })
    }
}

#[derive(Clone, Copy)]
pub enum Phase {
    Setup,
    Experiment,
}
