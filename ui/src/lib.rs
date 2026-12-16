pub mod animations;
pub mod components;
pub mod equipments;
pub mod experiment;
pub mod skeleton;
pub mod views;

#[cfg(test)]
mod tests {
    use crate::skeleton::equipment::Equipment;
    use std::path::Path;

    #[test]
    fn svg_assets_exist() {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("public");
        let assets = Equipment::ALL
            .into_iter()
            .map(Equipment::image)
            .chain([
                "assets/calorimeter.svg",
                "assets/calorimeter-liquid.svg",
                "assets/thermometer.svg",
                "assets/stirrer.svg",
                "assets/pour-cup.svg",
                "assets/pour-spoon.svg",
            ]);
        for asset in assets {
            assert!(public.join(asset).exists(), "missing {asset}");
        }
    }
}
