pub mod model;
pub mod run;
pub mod variable;
pub mod variables;

pub use model::{CurvePoint, Params, ReactionPreset, Readings};
pub use run::Experiment;
pub use crate::animations::show_dialog;
