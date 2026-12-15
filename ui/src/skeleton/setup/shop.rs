use crate::skeleton::Piece;
use crate::skeleton::dnd::{add_equipment_to_hand, add_to_hand, set_hand_over};
use crate::skeleton::elements::Element;
use labstage::Card;
use sycamore::prelude::*;
use web_sys::DragEvent;

#[component(inline_props)]
pub fn Shop(
    shop_open: Signal<bool>,
    expanded: Signal<Option<Element>>,
    cards: Signal<Vec<Card<Piece>>>,
    placed: Signal<Vec<Piece>>,
    calorimeter: Signal<Vec<Element>>,
    // equipments: Signal<Vec<Equipment>>,
    // elements: Signal<Vec<Element>>,
    message: Signal<Option<String>>,
    shop_result: impl Fn() -> String + 'static,
) -> View {
    view! {
        section(class="shop", aria-label="Shop") {
            div(class="shop-head") {
                h2 { "Shop" }
                button(
                    r#type="button",
                    class="shop-close",
                    on:click=move |_| { shop_open.set(false); expanded.set(None); },
                ) { "Close" }
            }
            p(class="shop-hint") {
                "Drag into your hand, then onto the bench or calorimeter."
            }
            div(class="shop-grid") {
                Indexed(list=cards, view=move |equipment| {
                    view! {
                        button(
                            r#type="button",
                            class="shop-card",
                            draggable="true",
                            aria-pressed=move || {
                                let in_hand = cards.with(|cards| {
                                    // TODO: This may cause weird filters
                                    cards.iter().any(|card| card.user_data == equipment.user_data)
                                });
                                let is_placed = placed.with(|placed| placed.contains(&equipment.user_data));
                                if in_hand || is_placed { "true" } else { "false" }
                            },
                            on:dragstart=move |ev: DragEvent| {
                                if let Some(transfer) = ev.data_transfer() {
                                    let _ = transfer.set_data("text/plain", equipment.user_data.equipment().expect("Piece is not equipment type").zone_id());
                                    transfer.set_effect_allowed("move");
                                }
                            },
                            on:dragend=move |_| set_hand_over(false),
                            on:click=move |_| {
                                let _ = add_equipment_to_hand(equipment.user_data.equipment().expect("Piece should be equipment type"), cards, placed);
                            },
                        ) {
                            strong { (equipment.data.name) }
                            span { "Equipment" }
                        }
                    }
                })
            }
            // div(class="shop-grid") {
            //     Indexed(list=cards, view=move |element| {
            //         view! {
            //             button(
            //                 r#type="button",
            //                 class="shop-card",
            //                 draggable="true",
            //                 aria-pressed=move || {
            //                     let in_hand = cards.with(|cards| {
            //                         cards.iter().any(|card| {
            //                             card.user_data == Piece::Element(element)
            //                         })
            //                     });
            //                     let in_cal = calorimeter.with(|c| c.contains(&element));
            //                     if in_hand || in_cal { "true" } else { "false" }
            //                 },
            //                 aria-expanded=move || if expanded.get_clone() == Some(element) { "true" } else { "false" },
            //                 on:dragstart=move |ev: DragEvent| {
            //                     if let Some(transfer) = ev.data_transfer() {
            //                         let _ = transfer.set_data("text/plain", element.card_id());
            //                         transfer.set_effect_allowed("move");
            //                     }
            //                 },
            //                 on:dragend=move |_| set_hand_over(false),
            //                 on:click=move |_| {
            //                     if expanded.get_clone() == Some(element) {
            //                         expanded.set(None);
            //                     } else {
            //                         expanded.set(Some(element));
            //                     }
            //                 },
            //             ) {
            //                 strong { (element.data.name) }
            //             }
            //         }
            //     })
            // }
            (move || {
                let Some(element) = expanded.get_clone() else { return view! {}; };
                let in_hand = cards.with(|cards| cards.iter().any(|c| c.user_data == Piece::Element(element)));
                let in_cal = calorimeter.with(|c| c.contains(&element));
                view! {
                    div(class="shop-detail") {
                        p(class="shop-detail-title") { (element.formula()) " — " (element.label()) }
                        p { (element.detail()) }
                        p(class="shop-detail-kind") {
                            (if element.is_liquid() { "Liquid: poured from a cup." } else { "Solid: added with a spoon." })
                        }
                        button(
                            r#type="button",
                            disabled=in_hand || in_cal,
                            on:click=move |_| {
                                let _ = add_to_hand(element, cards, calorimeter);
                            },
                        ) { (if in_cal { "In calorimeter" } else if in_hand { "In hand" } else { "Add to hand" }) }
                    }
                }
            })
            p(class="shop-result", "aria-live"="polite") { (shop_result) }
        }
    }
}
