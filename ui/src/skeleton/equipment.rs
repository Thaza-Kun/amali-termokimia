use crate::skeleton::Piece;
use labstage::{Card, CardData};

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

    pub fn image(self) -> &'static str {
        match self {
            Equipment::Calorimeter => "assets/card-calorimeter.svg",
            Equipment::Thermometer => "assets/thermometer.svg",
            Equipment::Stirrer => "assets/card-stirrer.svg",
        }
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
