use crate::skeleton::Piece;
use crate::skeleton::dnd::{add_piece_to_hand, set_hand_over};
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
    message: Signal<Option<String>>,
    shop_result: impl Fn() -> String + 'static,
) -> View {
    let catalog = create_signal(Piece::all());
    let _ = message; // reserved for future feedback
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
                Indexed(list=catalog, view=move |item| {
                    let piece = item.user_data;
                    view! {
                        button(
                            r#type="button",
                            class="shop-card",
                            draggable="true",
                            aria-pressed=move || {
                                let in_hand = cards.with(|c| c.iter().any(|c| c.user_data == piece));
                                let used = match piece {
                                    Piece::Equipment(eq) => placed.with(|p| p.contains(&Piece::Equipment(eq))),
                                    Piece::Element(el) => calorimeter.with(|c| c.contains(&el)),
                                };
                                if in_hand || used { "true" } else { "false" }
                            },
                            aria-expanded=move || match piece {
                                Piece::Element(el) if expanded.get_clone() == Some(el) => "true",
                                _ => "false",
                            },
                            on:dragstart=move |ev: DragEvent| {
                                if let Some(transfer) = ev.data_transfer() {
                                    let _ = transfer.set_data("text/plain", piece.card_id());
                                    transfer.set_effect_allowed("move");
                                }
                            },
                            on:dragend=move |_| set_hand_over(false),
                            on:click=move |_| match piece {
                                Piece::Equipment(_) => { let _ = add_piece_to_hand(piece, cards, placed, calorimeter); }
                                Piece::Element(el) => {
                                    if expanded.get_clone() == Some(el) { expanded.set(None); } else { expanded.set(Some(el)); }
                                }
                            },
                        ) {
                            strong { (item.data.name.clone()) }
                            span { (match piece { Piece::Equipment(_) => "Equipment", Piece::Element(_) => "Chemical" }) }
                        }
                    }
                })
            }
            (move || {
                let Some(element) = expanded.get_clone() else { return view! {}; };
                let piece = Piece::Element(element);
                let in_hand = cards.with(|cards| cards.iter().any(|c| c.user_data == piece));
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
                                let _ = add_piece_to_hand(piece, cards, placed, calorimeter);
                            },
                        ) { (if in_cal { "In calorimeter" } else if in_hand { "In hand" } else { "Add to hand" }) }
                    }
                }
            })
            p(class="shop-result", "aria-live"="polite") { (shop_result) }
        }
    }
}
