use crate::experiment::model::Params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub t_s: f32,
    pub temp_c: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Readings {
    pub id: u32,
    pub reaction: String,
    pub equation: String,
    pub initial_temp_c: f32,
    pub extreme_temp_c: f32,
    pub delta_temp_c: f32,
    pub time_s: f32,
    pub curve: Vec<CurvePoint>,
}

impl Readings {
    /// `time_s` and `extreme_temp_c` are the time and temperature of the run's
    /// hottest (exothermic) or coldest (endothermic) point.
    pub fn new(
        id: u32,
        params: &Params,
        time_s: f32,
        extreme_temp_c: f32,
        curve: Vec<CurvePoint>,
    ) -> Option<Self> {
        let params = params.clone().sanitized();
        if !time_s.is_finite() || time_s <= 0.01 || !extreme_temp_c.is_finite() {
            return None;
        }
        let preset = params.preset();
        Some(Self {
            id,
            reaction: preset.name.to_string(),
            equation: preset.equation.to_string(),
            initial_temp_c: params.initial_temp_c,
            extreme_temp_c,
            delta_temp_c: extreme_temp_c - params.initial_temp_c,
            time_s,
            curve,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiment::model::Params;

    #[test]
    fn readings_reject_a_run_without_time() {
        let params = Params::default();
        assert!(Readings::new(1, &params, 0.0, 30.0, Vec::new()).is_none());
        assert!(Readings::new(1, &params, 1.0, 30.0, Vec::new()).is_some());
    }
}
