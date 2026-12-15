use crate::experiment::Params;
use crate::skeleton::Piece;
use crate::skeleton::elements::{Element, reaction_of};
use crate::skeleton::equipment::Equipment;
use labstage::Card;
use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::DragEvent;

pub fn part_class(placed: Signal<Vec<Piece>>, equipment: Equipment) -> &'static str {
    if placed.with(|placed| placed.contains(&Piece::Equipment(equipment))) {
        "part is-placed"
    } else {
        "part"
    }
}

fn check_add(element: Element, contents: &[Element]) -> Result<(), String> {
    match contents {
        [] => Ok(()),
        [first] if *first == element => Err(format!(
            "{} is already in the calorimeter.",
            element.formula()
        )),
        [first] => match element.reaction_with(*first) {
            Some(_) => Ok(()),
            None => Err(format!(
                "{} and {} do not react in this lab.",
                first.formula(),
                element.formula()
            )),
        },
        _ => {
            Err("The calorimeter already has two reactants. Drag one back to the hand.".to_string())
        }
    }
}

pub fn add_to_hand(
    element: Element,
    cards: Signal<Vec<Card<Piece>>>,
    calorimeter: Signal<Vec<Element>>,
) -> bool {
    let in_hand = cards.with(|cards| {
        cards
            .iter()
            .any(|card| card.user_data == Piece::Element(element))
    });
    if in_hand || calorimeter.with(|contents| contents.contains(&element)) {
        return false;
    }
    cards.update(|cards| cards.push(element.card()));
    true
}

pub fn add_equipment_to_hand(
    equipment: Equipment,
    cards: Signal<Vec<Card<Piece>>>,
    placed: Signal<Vec<Piece>>,
) -> bool {
    let in_hand = cards.with(|cards| {
        cards
            .iter()
            .any(|card| card.user_data == Piece::Equipment(equipment))
    });
    if in_hand || placed.with(|placed| placed.contains(&Piece::Equipment(equipment))) {
        return false;
    }
    cards.update(|cards| cards.push(equipment.card()));
    true
}

pub fn add_to_calorimeter(
    element: Element,
    cards: Signal<Vec<Card<Piece>>>,
    calorimeter: Signal<Vec<Element>>,
    params: Signal<Params>,
    message: Signal<Option<String>>,
) -> bool {
    if let Err(reason) = check_add(element, &calorimeter.get_clone()) {
        message.set(Some(reason));
        return false;
    }
    cards.update(|cards| {
        cards.retain(|card| card.user_data != Piece::Element(element));
    });
    calorimeter.update(|contents| contents.push(element));
    if let Some(reaction) = reaction_of(&calorimeter.get_clone()) {
        params.update(|params| params.reaction = reaction);
    }
    message.set(None);
    true
}

pub fn return_to_hand(
    element: Element,
    cards: Signal<Vec<Card<Piece>>>,
    calorimeter: Signal<Vec<Element>>,
    message: Signal<Option<String>>,
) {
    calorimeter.update(|contents| contents.retain(|content| *content != element));
    if !cards.with(|cards| {
        cards
            .iter()
            .any(|card| card.user_data == Piece::Element(element))
    }) {
        cards.update(|cards| cards.push(element.card()));
    }
    message.set(None);
}

pub fn drop_targets_hand(ev: &DragEvent) -> bool {
    ev.target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .and_then(|element| element.closest(".ls-hand").ok().flatten())
        .is_some()
}

pub fn set_hand_over(over: bool) {
    if let Some(hand) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.query_selector(".ls-hand").ok().flatten())
    {
        let _ = hand.class_list().toggle_with_force("is-dragOver", over);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiment::model::ReactionPreset;

    #[test]
    fn dnd_every_reaction_preset_has_a_matching_shop_mix() {
        for (index, preset) in ReactionPreset::presets().iter().enumerate() {
            let [a, b] = mix_for_reaction(index);
            assert_eq!(a.reaction_with(b), Some(index), "{}", preset.name);
            assert_eq!(reaction_of(&[a, b]), Some(index));
        }
    }

    #[test]
    fn dnd_shop_mix_rejects_same_or_unsupported_elements() {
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
    fn dnd_shop_card_ids_round_trip() {
        for element in Element::ALL {
            assert_eq!(Element::from_card_id(element.card_id()), Some(element));
        }
        assert_eq!(Element::from_card_id("Calorimeter"), None);
    }

    #[test]
    fn dnd_check_add_reports_incompatibility() {
        assert!(check_add(Element::Water, &[]).is_ok());
        assert!(check_add(Element::HydrochloricAcid, &[Element::SodiumHydroxide]).is_ok());
        assert!(
            check_add(Element::Water, &[Element::HydrochloricAcid])
                .unwrap_err()
                .contains("do not react")
        );
        assert!(
            check_add(Element::SodiumHydroxide, &[Element::SodiumHydroxide])
                .unwrap_err()
                .contains("already")
        );
    }
}
