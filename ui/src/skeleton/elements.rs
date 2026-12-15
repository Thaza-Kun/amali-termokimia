use crate::skeleton::Piece;
use labstage::{Card, CardData};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Water,
    SodiumHydroxide,
    AmmoniumChloride,
    HydrochloricAcid,
    SodiumBicarbonate,
}

impl Element {
    pub const ALL: [Element; 5] = [
        Element::Water,
        Element::SodiumHydroxide,
        Element::AmmoniumChloride,
        Element::HydrochloricAcid,
        Element::SodiumBicarbonate,
    ];

    pub fn formula(self) -> &'static str {
        match self {
            Element::Water => "H₂O",
            Element::SodiumHydroxide => "NaOH",
            Element::AmmoniumChloride => "NH₄Cl",
            Element::HydrochloricAcid => "HCl",
            Element::SodiumBicarbonate => "NaHCO₃",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Element::Water => "Water",
            Element::SodiumHydroxide => "Sodium hydroxide",
            Element::AmmoniumChloride => "Ammonium chloride",
            Element::HydrochloricAcid => "Hydrochloric acid",
            Element::SodiumBicarbonate => "Sodium bicarbonate",
        }
    }

    pub fn is_liquid(self) -> bool {
        matches!(self, Element::Water | Element::HydrochloricAcid)
    }

    pub fn detail(self) -> &'static str {
        match self {
            Element::Water => "Liquid solvent. Poured from a cup.",
            Element::SodiumHydroxide => "Solid salt. Dissolves exothermically in water.",
            Element::AmmoniumChloride => "Solid salt. Dissolves endothermically in water.",
            Element::HydrochloricAcid => "Liquid acid. Poured from a cup.",
            Element::SodiumBicarbonate => "Solid salt. Reacts with acid and fizzes.",
        }
    }

    pub fn reaction_with(self, other: Self) -> Option<usize> {
        use Element::*;
        match (self, other) {
            (SodiumHydroxide, Water) | (Water, SodiumHydroxide) => Some(0),
            (AmmoniumChloride, Water) | (Water, AmmoniumChloride) => Some(1),
            (HydrochloricAcid, SodiumHydroxide) | (SodiumHydroxide, HydrochloricAcid) => Some(2),
            (SodiumBicarbonate, HydrochloricAcid) | (HydrochloricAcid, SodiumBicarbonate) => {
                Some(3)
            }
            _ => None,
        }
    }

    pub fn card_id(self) -> &'static str {
        match self {
            Element::Water => "element-water",
            Element::SodiumHydroxide => "element-sodium-hydroxide",
            Element::AmmoniumChloride => "element-ammonium-chloride",
            Element::HydrochloricAcid => "element-hydrochloric-acid",
            Element::SodiumBicarbonate => "element-sodium-bicarbonate",
        }
    }

    pub fn from_card_id(id: &str) -> Option<Self> {
        Element::ALL
            .into_iter()
            .find(|element| element.card_id() == id)
    }

    pub fn card(self) -> Card<Piece> {
        Card {
            id: self.card_id().into(),
            data: CardData::new(self.formula(), "", self.label()),
            user_data: Piece::Element(self),
            disabled: false,
        }
    }
}

pub fn mix_for_reaction(reaction: usize) -> [Element; 2] {
    match reaction {
        0 => [Element::SodiumHydroxide, Element::Water],
        1 => [Element::AmmoniumChloride, Element::Water],
        2 => [Element::HydrochloricAcid, Element::SodiumHydroxide],
        _ => [Element::SodiumBicarbonate, Element::HydrochloricAcid],
    }
}

pub fn reaction_of(elements: &[Element]) -> Option<usize> {
    match elements {
        [a, b] => a.reaction_with(*b),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiment::model::ReactionPreset;

    #[test]
    fn every_reaction_preset_has_a_matching_shop_mix() {
        for (index, preset) in ReactionPreset::presets().iter().enumerate() {
            let [a, b] = mix_for_reaction(index);
            assert_eq!(a.reaction_with(b), Some(index), "{}", preset.name);
            assert_eq!(reaction_of(&[a, b]), Some(index));
        }
    }

    #[test]
    fn shop_mix_rejects_same_or_unsupported_elements() {
        assert_eq!(Element::Water.reaction_with(Element::Water), None);
        assert_eq!(
            Element::Water.reaction_with(Element::HydrochloricAcid),
            None
        );
        assert_eq!(
            Element::HydrochloricAcid.reaction_with(Element::SodiumHydroxide),
            Some(2)
        );
    }

    #[test]
    fn shop_card_ids_round_trip() {
        for element in Element::ALL {
            assert_eq!(Element::from_card_id(element.card_id()), Some(element));
        }
        assert_eq!(Element::from_card_id("Calorimeter"), None);
    }
}
