use crate::experiment::Readings;
use sycamore::prelude::*;

pub fn chart(row: Readings) -> View {
    const W: f64 = 320.0;
    const H: f64 = 180.0;
    const LEFT: f64 = 34.0;
    const RIGHT: f64 = 10.0;
    const TOP: f64 = 12.0;
    const BOTTOM: f64 = 28.0;

    let x_max = row
        .curve
        .last()
        .map_or(1.0, |point| point.t_s as f64)
        .max(1.0);
    let (mut y_min, mut y_max) = (f64::MAX, f64::MIN);
    for point in &row.curve {
        let temp = point.temp_c as f64;
        y_min = y_min.min(temp);
        y_max = y_max.max(temp);
    }
    if !y_min.is_finite() || !y_max.is_finite() || (y_max - y_min).abs() < 0.2 {
        y_min -= 1.0;
        y_max += 1.0;
    }
    let pad = (y_max - y_min) * 0.15;
    let (y_min, y_max) = (y_min - pad, y_max + pad);

    let px = |t: f64| LEFT + (t / x_max) * (W - LEFT - RIGHT);
    let py = |temp: f64| TOP + (1.0 - (temp - y_min) / (y_max - y_min)) * (H - TOP - BOTTOM);
    let points = row
        .curve
        .iter()
        .map(|point| format!("{:.1},{:.1}", px(point.t_s as f64), py(point.temp_c as f64)))
        .collect::<Vec<_>>()
        .join(" ");

    view! {
        div(class="analysis-body") {
            h2 { (format!("Trial {} · {}", row.id, row.reaction)) }
            p(class="equation") {
                (format!(
                    "Initial {:.1} °C · {} {:.1} °C · ΔT {:+.1} °C",
                    row.initial_temp_c,
                    if row.delta_temp_c < 0.0 { "lowest" } else { "peak" },
                    row.extreme_temp_c,
                    row.delta_temp_c,
                ))
            }
            svg(class="analysis-graph", viewBox="0 0 320 180", "role"="img", aria-label="Temperature against time") {
                line(class="axis", x1="34", y1="12", x2="34", y2="152")
                line(class="axis", x1="34", y1="152", x2="310", y2="152")
                polyline(class="curve", points=points)
                text(class="axis-label", x="30", y="16", "text-anchor"="end") {
                    (format!("{y_max:.0}"))
                }
                text(class="axis-label", x="30", y="152", "text-anchor"="end") {
                    (format!("{y_min:.0}"))
                }
                text(class="axis-label", x="34", y="172", "text-anchor"="start") { "0 s" }
                text(class="axis-label", x="310", y="172", "text-anchor"="end") {
                    (format!("{x_max:.0} s"))
                }
            }
        }
    }
}
