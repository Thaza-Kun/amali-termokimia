pub mod ruler;
pub mod stepper;
pub mod view;

pub use view::Scale;

pub const RULER_WIDTH: f64 = 320.0;

pub fn snap_value(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let steps = ((value - min) / step).round();
    (min + steps * step).clamp(min, max)
}

pub fn ticks(min: f64, max: f64, step: f64) -> (String, usize) {
    let divisions = ((max - min) / step).round() as usize;
    let mut path = String::new();
    for index in 0..=divisions {
        let x = index as f64 * RULER_WIDTH / divisions as f64;
        let y = if index % 10 == 0 {
            10.0
        } else if index % 5 == 0 {
            16.0
        } else {
            21.0
        };
        path.push_str(&format!("M {x:.2} {y:.2} L {x:.2} 38 "));
    }
    (path, divisions)
}
