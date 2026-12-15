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
                Thermometer(temp_c=create_signal(28.0))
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
                                                path(class="cup", d="M0 0 L4 24 Q6 30 14 30 L26 30 Q34 30 36 24 L40 0 Z")
                                                line(class="pour-stream", x1="30", y1="30", x2="58", y2="68")
                                            }
                                        } else {
                                            view! {
                                                line(class="spoon-handle", x1="34", y1="0", x2="10", y2="24")
                                                ellipse(class="spoon-bowl", cx="6", cy="28", rx="9", ry="5")
                                                circle(class="pour-grain", cx="2", cy="62", r="2")
                                                circle(class="pour-grain", cx="-4", cy="68", r="1.6")
                                                circle(class="pour-grain", cx="-10", cy="72", r="1.4")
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
