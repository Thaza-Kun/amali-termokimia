pub mod params;
pub mod preset;
pub mod readings;

pub use params::{Params, Role, Variable};
pub use preset::ReactionPreset;
pub use readings::{CurvePoint, Readings};

pub const MIN_TEMP_C: f32 = 10.0;
pub const MAX_TEMP_C: f32 = 40.0;
pub const DEFAULT_TEMP_C: f32 = 28.0;
pub const TEMP_STEP_C: f32 = 0.5;
pub const MIN_CONC_SCALE: f32 = 0.5;
pub const MAX_CONC_SCALE: f32 = 2.0;
pub const CONC_STEP: f32 = 0.05;
pub const DURATION_S: f64 = 180.0;
