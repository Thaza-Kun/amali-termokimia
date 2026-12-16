use crate::skeleton::elements::Element;
use crate::skeleton::equipment::Equipment;
use labstage::Card;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Equipment(Equipment),
    Element(Element),
}

impl Piece {
    pub fn equipment(&self) -> Option<Equipment> {
        match self {
            Piece::Equipment(e) => Some(*e),
            Piece::Element(_) => None,
        }
    }

    pub fn element(&self) -> Option<Element> {
        match self {
            Piece::Element(e) => Some(*e),
            Piece::Equipment(_) => None,
        }
    }

    pub fn card_id(self) -> &'static str {
        match self {
            Piece::Equipment(e) => e.zone_id(),
            Piece::Element(e) => e.card_id(),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Piece::Equipment(e) => e.label(),
            Piece::Element(e) => e.label(),
        }
    }

    pub fn card(self) -> Card<Self> {
        match self {
            Piece::Equipment(e) => e.card(),
            Piece::Element(e) => e.card(),
        }
    }

    pub fn from_card_id(id: &str) -> Option<Self> {
        Equipment::from_card_id(id)
            .map(Piece::Equipment)
            .or_else(|| Element::from_card_id(id).map(Piece::Element))
    }

    pub fn all() -> Vec<Card<Self>> {
        Equipment::ALL
            .into_iter()
            .map(Piece::Equipment)
            .chain(Element::ALL.into_iter().map(Piece::Element))
            .map(Piece::card)
            .collect()
    }
}
