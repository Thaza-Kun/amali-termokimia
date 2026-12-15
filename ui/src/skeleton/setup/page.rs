use crate::components::header::Header;
use crate::experiment::{Params, ReactionPreset};
use crate::skeleton::Piece;
use crate::skeleton::dnd::{
    add_equipment_to_hand, add_to_calorimeter, add_to_hand, drop_targets_hand, return_to_hand,
    set_hand_over,
};
use crate::skeleton::elements::{Element, reaction_of};
use crate::skeleton::equipment::{Equipment, EquipmentLocation};
use crate::skeleton::setup::{Apparatus, ContentChip, Shop};
use labstage::{Card, DropEvent, DropZone, Stage};
use sycamore::prelude::*;
use wasm_bindgen::JsCast;

#[component(inline_props)]
pub fn SetupPage(
    phase: Signal<crate::skeleton::Phase>,
    params: Signal<Params>,
    placed: Signal<Vec<Piece>>,
    cards: Signal<Vec<Card<Piece>>>,
    calorimeter: Signal<Vec<Element>>,
    poured: Signal<bool>,
) -> View {
    let shop_open = create_signal(false);
    let expanded = create_signal(None::<Element>);
    let message = create_signal(None::<String>);
    let pouring = create_signal(false);
    let filled = create_memo(move || poured.get() || pouring.get());
    create_effect(move || {
        if calorimeter.with(|c| c.is_empty()) {
            poured.set(false);
        }
    });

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
    let backdrop = view! {Apparatus(
        placed=placed,
        calorimeter=calorimeter,
        poured=poured,
        pouring=pouring,
        filled=filled
    )};
    let on_drop = Box::new(
        move |ev: DropEvent<Piece, EquipmentLocation>| match ev.card {
            Piece::Equipment(equipment) => {
                if equipment != ev.location.equipment {
                    return false;
                }
                if !placed.with(|placed| placed.contains(&Piece::Equipment(equipment))) {
                    placed.update(|placed| placed.push(Piece::Equipment(equipment)));
                }
                cards.update(|cards| cards.retain(|card| card.id != ev.card_id));
                true
            }
            Piece::Element(element) => {
                if ev.location.equipment != Equipment::Calorimeter {
                    return false;
                }
                if !placed.with(|placed| placed.contains(&Piece::Equipment(Equipment::Calorimeter)))
                {
                    message.set(Some("Place the calorimeter first.".to_string()));
                    return false;
                }
                add_to_calorimeter(element, cards, calorimeter, params, message)
            }
        },
    );
    let shop_result = move || {
        if let Some(reason) = message.get_clone() {
            return reason;
        }
        let contents = calorimeter.get_clone();
        if let [a, b] = contents.as_slice()
            && let Some(index) = a.reaction_with(*b)
        {
            return format!(
                "{} + {} → {}",
                a.formula(),
                b.formula(),
                ReactionPreset::presets()[index].name,
            );
        }
        match contents.as_slice() {
            [a] => format!("{} in the calorimeter — add its partner.", a.formula()),
            [] => "Pick an element, then drag it onto the calorimeter.".to_string(),
            _ => "No reaction in this lab. Pick a different pair.".to_string(),
        }
    };
    let on_hand_dragover = move |ev: web_sys::DragEvent| {
        if drop_targets_hand(&ev) {
            ev.prevent_default();
            set_hand_over(true);
            if let Some(transfer) = ev.data_transfer() {
                transfer.set_drop_effect("move");
            }
        } else {
            set_hand_over(false);
        }
    };
    let on_hand_drop = move |ev: web_sys::DragEvent| {
        set_hand_over(false);
        if !drop_targets_hand(&ev) {
            return;
        }
        ev.prevent_default();
        let id = ev
            .data_transfer()
            .and_then(|transfer| transfer.get_data("text/plain").ok())
            .unwrap_or_default();
        if let Some(element) = Element::from_card_id(&id) {
            if calorimeter.with(|contents| contents.contains(&element)) {
                return_to_hand(element, cards, calorimeter, message);
            } else {
                let _ = add_to_hand(element, cards, calorimeter);
            }
        } else if let Some(equipment) = Equipment::from_card_id(&id) {
            let _ = add_equipment_to_hand(equipment, cards, placed);
        }
    };
    view! {
        div(class="shell") {
            Header {}
            main(class=move || if shop_open.get() { "main is-shop-open" } else { "main" }, on:dragover=on_hand_dragover, on:drop=on_hand_drop) {
                Stage(cards=*cards, zones=*zones, backdrop=backdrop, on_drop=on_drop)
                div(class="contents", aria-label="Calorimeter contents") {
                    Indexed(list=calorimeter, view=move |element| {
                        view! {
                            ContentChip(element=element, cards=cards, calorimeter=calorimeter, message=message)
                        }
                    })
                }
                p(class="setup-message", aria-live="polite") {
                    (move || message.get_clone().unwrap_or_default())
                }
            }
            (if shop_open.get() {
                view! {
                    Shop(
                        shop_open=shop_open,
                        expanded=expanded,
                        cards=cards,
                        placed=placed,
                        calorimeter=calorimeter,
                        // equipments=equipments,
                        // elements=elements,
                        message=message,
                        shop_result=shop_result,
                    )
                }
            } else {
                view! {}
            })
            footer(class="bottom setup-bottom") {
                div(class="actions") {
                    button(on:click=move |_| shop_open.set(!shop_open.get_untracked())) {
                        "🛒 Shop"
                    }
                }
                div(class="primary") {
                    button(
                        disabled=move || pouring.get() || calorimeter.with(|contents| reaction_of(contents).is_none()),
                        on:click=move |_| {
                            if pouring.get_untracked() { return; }
                            pouring.set(true);
                            let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
                                poured.set(true);
                                pouring.set(false);
                                phase.set(crate::skeleton::Phase::Experiment);
                            });
                            web_sys::window()
                                .unwrap()
                                .set_timeout_with_callback_and_timeout_and_arguments_0(
                                    cb.as_ref().unchecked_ref(),
                                    900,
                                )
                                .unwrap();
                        },
                    ) { (move || if pouring.get() { "Pouring..." } else { "Done" }) }
                }
            }
        }
    }
}
