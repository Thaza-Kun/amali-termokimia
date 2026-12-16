use crate::equipments::{Calorimeter, Stirrer, Thermometer};
use crate::skeleton::Piece;
use crate::skeleton::dnd::part_class;
use crate::skeleton::elements::Element;
use crate::skeleton::equipment::Equipment;
use sycamore::prelude::*;

#[component(inline_props)]
pub fn Apparatus(
    placed: Signal<Vec<Piece>>,
    calorimeter: Signal<Vec<Element>>,
    poured: Signal<bool>,
    pouring: Signal<bool>,
    filled: ReadSignal<bool>,
) -> View {
    view! {
        svg(class="apparatus", viewBox="0 0 200 190", "role"="img", aria-label="Calorimeter") {
            g(class=move || part_class(placed, Equipment::Calorimeter)) {
                Calorimeter(filled=filled)
            }
            g(class=move || part_class(placed, Equipment::Thermometer)) {
                Thermometer(temp_c=create_signal(crate::experiment::model::DEFAULT_TEMP_C))
            }
            g(class=move || part_class(placed, Equipment::Stirrer)) {
                Stirrer {}
            }
            (move || {
                let items = calorimeter.get_clone();
                if items.is_empty() || poured.get() { return view! {}; }
                let pouring_now = pouring.get();
                view! {
                    g(class="pour-group") {
                        Indexed(list=create_signal(items), view=move |element| {
                            let (tool, x, y) = if element.is_liquid() { ("cup", 28.0, 44.0) } else { ("spoon", 148.0, 48.0) };
                            let cls = if pouring_now { format!("pour pour-{tool} is-pouring") } else { format!("pour pour-{tool}") };
                            view! {
                                g(transform=format!("translate({x} {y})")) {
                                    g(class=cls) {
                                        (if element.is_liquid() {
                                            view! {
                                                image(href="assets/pour-cup.svg", x="0", y="0", width="64", height="72")
                                            }
                                        } else {
                                            view! {
                                                image(href="assets/pour-spoon.svg", x="-12", y="0", width="48", height="74")
                                            }
                                        })
                                    }
                                }
                            }
                        })
                    }
                }
            })
        }
    }
}
