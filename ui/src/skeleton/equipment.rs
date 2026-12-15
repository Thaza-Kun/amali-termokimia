use crate::skeleton::Piece;
use labstage::{Card, CardData};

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
pub enum Equipment {
    Calorimeter,
    Thermometer,
    Stirrer,
}

impl Equipment {
    pub const ALL: [Equipment; 3] = [
        Equipment::Calorimeter,
        Equipment::Thermometer,
        Equipment::Stirrer,
    ];

    pub fn from_card_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.zone_id() == id)
    }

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

    pub fn card(self) -> Card<Piece> {
        Card {
            id: self.zone_id().into(),
            data: CardData::new(self.label(), self.image(), ""),
            user_data: Piece::Equipment(self),
            disabled: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct EquipmentLocation {
    pub equipment: Equipment,
}
