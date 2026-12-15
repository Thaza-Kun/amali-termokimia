use crate::skeleton::Piece;
use crate::skeleton::dnd::return_to_hand;
use crate::skeleton::elements::Element;
use labstage::Card;
use sycamore::prelude::*;
use web_sys::DragEvent;

#[component(inline_props)]
pub fn ContentChip(
    element: Element,
    cards: Signal<Vec<Card<Piece>>>,
    calorimeter: Signal<Vec<Element>>,
    message: Signal<Option<String>>,
) -> View {
    view! {
        button(
            r#type="button",
            class="content-chip",
            draggable="true",
            title="Drag back to hand",
            on:dragstart=move |ev: DragEvent| {
                if let Some(transfer) = ev.data_transfer() {
                    let _ = transfer.set_data("text/plain", element.card_id());
                    transfer.set_effect_allowed("move");
                }
            },
            on:click=move |_| {
                return_to_hand(element, cards, calorimeter, message);
            },
        ) {
            span(class="content-tool") {
                (if element.is_liquid() { "cup" } else { "spoon" })
            }
            (element.formula())
        }
    }
}
