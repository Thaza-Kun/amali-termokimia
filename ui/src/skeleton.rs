use crate::components::header::Header;
use crate::experiment::variables::VariablesView;
use crate::experiment::{Experiment, Params, ReactionPreset, Readings, show_dialog};
use crate::views::results::ResultsView;
use sycamore::prelude::*;
use wasm_bindgen::JsCast;

use labstage::{Card, CardData, DropEvent, DropZone, Stage};

#[derive(Clone, Copy)]
enum Phase {
    Setup,
    Experiment,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece {
    Equipment(Equipment),
    Element(Element),
}

fn svg_image(svg: &str) -> String {
    format!(
        "data:image/svg+xml,{}",
        svg.replace('#', "%23")
            .replace('<', "%3C")
            .replace('>', "%3E")
            .replace(' ', "%20")
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Equipment {
    Calorimeter,
    Thermometer,
    Stirrer,
}

impl Equipment {
    const ALL: [Equipment; 3] = [
        Equipment::Calorimeter,
        Equipment::Thermometer,
        Equipment::Stirrer,
    ];

    pub fn zone_id(self) -> &'static str {
        match self {
            Equipment::Calorimeter => "Calorimeter",
            Equipment::Thermometer => "Thermometer",
            Equipment::Stirrer => "Stirrer",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Equipment::Calorimeter => "Calorimeter",
            Equipment::Thermometer => "Thermometer",
            Equipment::Stirrer => "Stirrer",
        }
    }

    pub fn image(self) -> String {
        let svg = match self {
            Equipment::Calorimeter => {
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='50 70 100 96'><path d='M58 78 L58 146 Q58 160 72 160 L128 160 Q142 160 142 146 L142 78' fill='none' stroke='#8d99ae' stroke-width='4'/><line x1='54' y1='78' x2='146' y2='78' stroke='#edf2f4' stroke-width='3'/><path d='M62 104 L62 145 Q62 156 74 156 L126 156 Q138 156 138 145 L138 104 Z' fill='#7fb7e8'/></svg>"
            }
            Equipment::Thermometer => {
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='88 30 24 122'><line x1='100' y1='36' x2='100' y2='140' stroke='#8d99ae' stroke-width='5' stroke-linecap='round'/><circle cx='100' cy='146' r='6' fill='#c9d3e6' stroke='#edf2f4' stroke-width='2'/><line x1='100' y1='80' x2='100' y2='140' stroke='#e86c00' stroke-width='3' stroke-linecap='round'/></svg>"
            }
            Equipment::Stirrer => {
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='115 32 22 116'><line x1='126' y1='38' x2='126' y2='132' stroke='#8d99ae' stroke-width='4' stroke-linecap='round'/><line x1='119' y1='38' x2='133' y2='38' stroke='#edf2f4' stroke-width='4' stroke-linecap='round'/><circle cx='126' cy='137' r='6' fill='none' stroke='#8d99ae' stroke-width='3'/></svg>"
            }
        };
        svg_image(svg)
    }

    fn card(self) -> Card<Piece> {
        Card {
            id: self.zone_id().into(),
            data: CardData::new(self.label(), self.image(), ""),
            user_data: Piece::Equipment(self),
            disabled: false,
        }
    }
}

#[derive(Clone, PartialEq)]
struct EquipmentLocation {
    equipment: Equipment,
}

fn part_class(placed: Signal<Vec<Equipment>>, equipment: Equipment) -> &'static str {
    if placed.with(|placed| placed.contains(&equipment)) {
        "part is-placed"
    } else {
        "part"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Element {
    Water,
    SodiumHydroxide,
    AmmoniumChloride,
    HydrochloricAcid,
    SodiumBicarbonate,
}

impl Element {
    const ALL: [Element; 5] = [
        Element::Water,
        Element::SodiumHydroxide,
        Element::AmmoniumChloride,
        Element::HydrochloricAcid,
        Element::SodiumBicarbonate,
    ];

    fn formula(self) -> &'static str {
        match self {
            Element::Water => "H₂O",
            Element::SodiumHydroxide => "NaOH",
            Element::AmmoniumChloride => "NH₄Cl",
            Element::HydrochloricAcid => "HCl",
            Element::SodiumBicarbonate => "NaHCO₃",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Element::Water => "Water",
            Element::SodiumHydroxide => "Sodium hydroxide",
            Element::AmmoniumChloride => "Ammonium chloride",
            Element::HydrochloricAcid => "Hydrochloric acid",
            Element::SodiumBicarbonate => "Sodium bicarbonate",
        }
    }

    fn is_liquid(self) -> bool {
        matches!(self, Element::Water | Element::HydrochloricAcid)
    }

    fn detail(self) -> &'static str {
        match self {
            Element::Water => "Liquid solvent. Poured from a cup.",
            Element::SodiumHydroxide => "Solid salt. Dissolves exothermically in water.",
            Element::AmmoniumChloride => "Solid salt. Dissolves endothermically in water.",
            Element::HydrochloricAcid => "Liquid acid. Poured from a cup.",
            Element::SodiumBicarbonate => "Solid salt. Reacts with acid and fizzes.",
        }
    }

    fn reaction_with(self, other: Self) -> Option<usize> {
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

    fn card_id(self) -> &'static str {
        match self {
            Element::Water => "element-water",
            Element::SodiumHydroxide => "element-sodium-hydroxide",
            Element::AmmoniumChloride => "element-ammonium-chloride",
            Element::HydrochloricAcid => "element-hydrochloric-acid",
            Element::SodiumBicarbonate => "element-sodium-bicarbonate",
        }
    }

    fn from_card_id(id: &str) -> Option<Self> {
        Element::ALL
            .into_iter()
            .find(|element| element.card_id() == id)
    }

    fn card(self) -> Card<Piece> {
        Card {
            id: self.card_id().into(),
            data: CardData::new(self.formula(), "", self.label()),
            user_data: Piece::Element(self),
            disabled: false,
        }
    }
}

#[cfg(test)]
fn mix_for_reaction(reaction: usize) -> [Element; 2] {
    match reaction {
        0 => [Element::SodiumHydroxide, Element::Water],
        1 => [Element::AmmoniumChloride, Element::Water],
        2 => [Element::HydrochloricAcid, Element::SodiumHydroxide],
        _ => [Element::SodiumBicarbonate, Element::HydrochloricAcid],
    }
}

fn reaction_of(elements: &[Element]) -> Option<usize> {
    match elements {
        [a, b] => a.reaction_with(*b),
        _ => None,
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

fn add_to_hand(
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

fn add_to_calorimeter(
    element: Element,
    cards: Signal<Vec<Card<Piece>>>,
    calorimeter: Signal<Vec<Element>>,
    params: Signal<Params>,
    message: Signal<Option<String>>,
    pour: Signal<Option<Element>>,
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
    pour.set(Some(element));
    true
}

fn return_to_hand(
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

fn drop_targets_hand(ev: &web_sys::DragEvent) -> bool {
    ev.target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .and_then(|element| element.closest(".ls-hand").ok().flatten())
        .is_some()
}

fn set_hand_over(over: bool) {
    if let Some(hand) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.query_selector(".ls-hand").ok().flatten())
    {
        let _ = hand.class_list().toggle_with_force("is-dragOver", over);
    }
}

#[component(inline_props)]
pub fn SetupPage(
    phase: Signal<Phase>,
    params: Signal<Params>,
    placed: Signal<Vec<Equipment>>,
    cards: Signal<Vec<Card<Piece>>>,
) -> View {
    use crate::equipments::{Calorimeter, Stirrer, Thermometer};

    let shop_open = create_signal(false);
    let calorimeter = create_signal(Vec::<Element>::new());
    let message = create_signal(None::<String>);
    let pour = create_signal(None::<Element>);
    let filled = create_memo(move || !calorimeter.get_clone().is_empty());
    let elements = create_signal(Element::ALL.to_vec());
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
    let backdrop = view! {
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
        }
    };
    let on_drop = Box::new(
        move |ev: DropEvent<Piece, EquipmentLocation>| match ev.card {
            Piece::Equipment(equipment) => {
                if equipment != ev.location.equipment {
                    return false;
                }
                if !placed.with(|placed| placed.contains(&equipment)) {
                    placed.update(|placed| placed.push(equipment));
                }
                cards.update(|cards| cards.retain(|card| card.id != ev.card_id));
                true
            }
            Piece::Element(element) => {
                if ev.location.equipment != Equipment::Calorimeter {
                    return false;
                }
                if !placed.with(|placed| placed.contains(&Equipment::Calorimeter)) {
                    message.set(Some("Place the calorimeter first.".to_string()));
                    return false;
                }
                add_to_calorimeter(element, cards, calorimeter, params, message, pour)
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
        if let Some(poured) = pour.get_clone() {
            return format!(
                "{} {}: {}",
                if poured.is_liquid() {
                    "Pouring"
                } else {
                    "Adding"
                },
                poured.formula(),
                poured.detail(),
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
            pour.set(None);
            let _ = add_to_hand(element, cards, calorimeter);
        }
    };
    view! {
        div(class="shell") {
            Header {}
            main(class="main", on:dragover=on_hand_dragover, on:drop=on_hand_drop) {
                Stage(cards=*cards, zones=*zones, backdrop=backdrop, on_drop=on_drop)
                div(class="contents") {
                    Indexed(list=calorimeter, view=move |element| {
                        view! {
                            button(
                                r#type="button",
                                class="content-chip",
                                on:click=move |_| {
                                    return_to_hand(element, cards, calorimeter, message);
                                    pour.set(None);
                                },
                            ) { (element.formula()) }
                        }
                    })
                }
                p(class="setup-message", aria-live="polite") {
                    (move || message.get_clone().unwrap_or_default())
                }
            }
            (if shop_open.get() {
                view! {
                    section(class="shop", aria-label="Shop") {
                        div(class="shop-head") {
                            h2 { "Shop" }
                            button(
                                r#type="button",
                                class="shop-close",
                                on:click=move |_| shop_open.set(false),
                            ) { "Close" }
                        }
                        p(class="shop-hint") {
                            "Drag an element into your hand, then drag it onto the calorimeter. Click also picks up."
                        }
                        div(class="shop-grid") {
                            Indexed(list=elements, view=move |element| {
                                view! {
                                    button(
                                        r#type="button",
                                        class="shop-card",
                                        draggable="true",
                                        aria-pressed=move || {
                                            let in_hand = cards.with(|cards| {
                                                cards.iter().any(|card| {
                                                    card.user_data == Piece::Element(element)
                                                })
                                            });
                                            let in_calorimeter =
                                                calorimeter.with(|contents| contents.contains(&element));
                                            if in_hand || in_calorimeter { "true" } else { "false" }
                                        },
                                        on:dragstart=move |ev: web_sys::DragEvent| {
                                            if let Some(transfer) = ev.data_transfer() {
                                                let _ = transfer.set_data("text/plain", element.card_id());
                                                transfer.set_effect_allowed("move");
                                            }
                                        },
                                        on:dragend=move |_| set_hand_over(false),
                                        on:click=move |_| {
                                            pour.set(None);
                                            let _ = add_to_hand(element, cards, calorimeter);
                                        },
                                    ) {
                                        strong { (element.formula()) }
                                        span { (element.label()) }
                                        span { (element.detail()) }
                                    }
                                }
                            })
                        }
                        p(class="shop-result", "aria-live"="polite") { (shop_result) }
                    }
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
                        disabled=move || calorimeter.with(|contents| reaction_of(contents).is_none()),
                        on:click=move |_| phase.set(Phase::Experiment),
                    ) { "Done" }
                }
            }
        }
    }
}

#[component(inline_props)]
pub fn ExperimentPage(phase: Signal<Phase>, params: Signal<Params>) -> View {
    let running = create_signal(false);
    let stop_requested = create_signal(false);
    let readings = create_signal(Vec::<Readings>::new());
    let dialog_ref = create_node_ref();
    let results_dialog = create_node_ref();

    view! {
        div(class="shell") {
            Header {}
            Experiment(
                running=running,
                stop_requested=stop_requested,
                readings=readings,
                params=params,
            )
            footer(class="bottom") {
                div(class="actions") {
                    button(
                        on:click=move |_| {
                            stop_requested.set(false);
                            running.set(false);
                            phase.set(Phase::Setup);
                        },
                    ) { "⚙ Setup" }
                    button(on:click=move |_| show_dialog(dialog_ref)) { "Variables" }
                    button(
                        disabled=move || readings.with(Vec::is_empty),
                        on:click=move |_| show_dialog(results_dialog),
                    ) { "Results" }
                    button(
                        on:click=move |_| {
                            stop_requested.set(false);
                            running.set(false);
                            readings.set(Vec::new());
                            params.set(Params::default());
                        },
                    ) { "Reset" }
                }
                div(class="primary") {
                    button(
                        on:click=move |_| {
                            if running.get_untracked() {
                                stop_requested.set(true);
                            } else {
                                running.set(true);
                            }
                        },
                    ) { (if running.get() { "Stop" } else { "Start" }) }
                }
            }
        }
        VariablesView(dialog_ref=dialog_ref, params=params)
        ResultsView(dialog_ref=results_dialog, readings=readings)
    }
}

#[component]
pub fn Skeleton() -> View {
    let phase = create_signal(Phase::Setup);
    let params = create_signal(Params::default());
    let placed = create_signal(Vec::<Equipment>::new());
    let cards = create_signal(
        Equipment::ALL
            .iter()
            .map(|&equipment| equipment.card())
            .collect::<Vec<_>>(),
    );
    view! {
        style { (include_str!("styles.css")) }
        (match phase.get() {
            Phase::Setup => view! {
                SetupPage(phase=phase, params=params, placed=placed, cards=cards)
            },
            Phase::Experiment => view! { ExperimentPage(phase=phase, params=params) },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn calorimeter_accepts_only_a_reacting_pair() {
        assert!(check_add(Element::Water, &[]).is_ok());
        assert!(check_add(Element::SodiumHydroxide, &[Element::Water]).is_ok());
        assert!(check_add(Element::Water, &[Element::Water]).is_err());
        assert!(check_add(Element::HydrochloricAcid, &[Element::Water]).is_err());
        assert!(
            check_add(
                Element::Water,
                &[Element::SodiumHydroxide, Element::HydrochloricAcid]
            )
            .is_err()
        );
        assert_eq!(
            reaction_of(&[Element::HydrochloricAcid, Element::SodiumHydroxide]),
            Some(2)
        );
        assert_eq!(reaction_of(&[Element::Water]), None);
        assert_eq!(reaction_of(&[]), None);
    }
}
