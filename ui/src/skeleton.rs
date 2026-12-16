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
    pub fn equipment(&self) -> Option<Equipment> {
        match self {
            Piece::Equipment(equipment) => Some(*equipment),
            Piece::Element(_) => None,
        }
    }

    pub fn element(&self) -> Option<Element> {
        match self {
            Piece::Element(element) => Some(*element),
            Piece::Equipment(_) => None,
        }
    }

    pub fn card_id(self) -> &'static str {
        match self {
            Piece::Equipment(equipment) => equipment.zone_id(),
            Piece::Element(element) => element.card_id(),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Piece::Equipment(equipment) => equipment.label(),
            Piece::Element(element) => element.label(),
        }
    }

    fn card(self) -> Card<Self> {
        match self {
            Piece::Equipment(equipment) => equipment.card(),
            Piece::Element(element) => element.card(),
        }
    }

    pub fn from_card_id(id: &str) -> Option<Self> {
        Equipment::from_card_id(id)
            .map(Piece::Equipment)
            .or_else(|| Element::from_card_id(id).map(Piece::Element))
    }

    fn all() -> Vec<Card<Self>> {
        Equipment::ALL
            .into_iter()
            .map(Piece::Equipment)
            .chain(Element::ALL.into_iter().map(Piece::Element))
            .map(Piece::card)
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
    let cards: Signal<Vec<labstage::Card<Piece>>> = create_signal(Vec::new());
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
