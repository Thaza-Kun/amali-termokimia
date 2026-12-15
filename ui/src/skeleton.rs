pub mod dnd;
pub mod elements;
pub mod equipment;
pub mod experiment_page;
pub mod setup;

use crate::experiment::Params;
use crate::skeleton::elements::Element;
use crate::skeleton::equipment::Equipment;
use crate::skeleton::experiment_page::ExperimentPage;
use crate::skeleton::setup::SetupPage;
use labstage::Card;
use sycamore::prelude::*;

#[derive(Clone, Copy)]
pub enum Phase {
    Setup,
    Experiment,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Equipment(crate::skeleton::equipment::Equipment),
    Element(crate::skeleton::elements::Element),
}

impl Piece {
    fn equipment(&self) -> Option<Equipment> {
        match self {
            Piece::Equipment(equipment) => Some(*equipment),
            Piece::Element(_) => None,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Piece::Equipment(equipment) => equipment.label(),
            Piece::Element(element) => element.label(),
        }
    }

    fn all() -> Vec<Card<Self>> {
        let mut v = Vec::new();
        let equipments = Equipment::ALL.into_iter().map(|eq| Piece::Equipment(eq));
        let elements = Element::ALL.into_iter().map(|el| Piece::Element(el));

        v.extend_from_slice(&equipments.collect::<Vec<Piece>>());
        v.extend_from_slice(&elements.collect::<Vec<Piece>>());
        v.into_iter()
            .map(|p| Card {
                id: p.name().into(),
                data: labstage::CardData {
                    name: p.name().into(),
                    image: p.name().into(),
                    description: p.name().into(),
                },
                user_data: p,
                disabled: false,
            })
            .collect()
    }
}

#[component]
pub fn Skeleton() -> View {
    let phase = create_signal(Phase::Setup);
    let params = create_signal(Params::default());
    let placed = create_signal(Vec::<Piece>::new());
    let calorimeter = create_signal(Vec::<crate::skeleton::elements::Element>::new());
    let poured = create_signal(false);
    let elements = create_signal(Element::ALL.to_vec());
    let cards: Signal<Vec<labstage::Card<Piece>>> = create_signal(Piece::all());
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
