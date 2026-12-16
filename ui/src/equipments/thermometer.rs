use sycamore::prelude::*;

use crate::animations::mercury_y;

const COLUMN_LEFT: f32 = 98.4;
const COLUMN_RIGHT: f32 = 101.6;
const COLUMN_CENTRE: f32 = 100.0;
const COLUMN_BOTTOM: f32 = 146.0;
const MENISCUS_RISE: f32 = 3.2;

fn meniscus_points(temp_c: f32) -> (f32, f32) {
    let edge_y = mercury_y(temp_c);
    (edge_y, edge_y - MENISCUS_RISE)
}

pub(crate) fn column_path(temp_c: f32) -> String {
    let (edge_y, control_y) = meniscus_points(temp_c);
    format!(
        "M{COLUMN_LEFT} {COLUMN_BOTTOM} L{COLUMN_LEFT} {edge_y:.1} \
         Q{COLUMN_CENTRE} {control_y:.1} {COLUMN_RIGHT} {edge_y:.1} \
         L{COLUMN_RIGHT} {COLUMN_BOTTOM} Z"
    )
}

pub(crate) fn meniscus_path(temp_c: f32) -> String {
    let (edge_y, control_y) = meniscus_points(temp_c);
    format!("M{COLUMN_LEFT} {edge_y:.1} Q{COLUMN_CENTRE} {control_y:.1} {COLUMN_RIGHT} {edge_y:.1}")
}

fn ticks_path() -> String {
    let mut d = String::new();
    for temp in (0..=70).step_by(10) {
        let y = mercury_y(temp as f32);
        let x_end = if temp % 20 == 0 { 107.0 } else { 105.8 };
        d.push_str(&format!("M103.5 {y:.1} H{x_end} "));
    }
    d.trim_end().to_string()
}

#[component(inline_props)]
pub fn Thermometer(temp_c: Signal<f32>) -> View {
    view! {
        g(class="thermometer") {
            path(class="tick", d=ticks_path())
            Indexed(
                list=vec![0.0f32, 20.0, 40.0, 60.0],
                view=move |temp| {
                    view! {
                        text(
                            class="tick-label",
                            x="108.5",
                            y=format!("{:.1}", mercury_y(temp) + 2.2),
                        ) {
                            (format!("{}", temp as u32))
                        }
                    }
                },
            )
            path(
                class="stem",
                d="M96.5 140 L96.5 42 Q96.5 36 100 36 Q103.5 36 103.5 42 L103.5 140",
            )
            circle(class="bulb", cx="100", cy="146", r="7")
            circle(class="mercury", cx="100", cy="146", r="4.8")
            path(
                class="mercury",
                id="mercury-column",
                d=move || column_path(temp_c.get()),
            )
            path(
                class="meniscus",
                id="meniscus",
                d=move || meniscus_path(temp_c.get()),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meniscus_sits_above_column_edges_and_moves_with_temperature() {
        let (edge, control) = meniscus_points(28.0);
        let apex = (edge + control) / 2.0;
        assert!(apex < edge, "meniscus dome should rise above its edges");
        assert!(meniscus_points(40.0).0 < edge);
        assert!(meniscus_points(10.0).0 > edge);
    }

    #[test]
    fn meniscus_stays_inside_the_glass_at_the_scale_ends() {
        for temp in [-5.0, 0.0, 28.0, 70.0, 100.0] {
            let (edge, control) = meniscus_points(temp);
            let apex = (edge + control) / 2.0;
            assert!((36.0..=140.0).contains(&apex), "temp {temp} apex {apex}");
            assert!((36.0..=140.0).contains(&edge), "temp {temp} edge {edge}");
        }
        assert_eq!(meniscus_points(100.0), meniscus_points(70.0));
        assert_eq!(meniscus_points(-5.0), meniscus_points(0.0));
    }

    #[test]
    fn paths_describe_the_same_meniscus_curve() {
        let column = column_path(28.0);
        let meniscus = meniscus_path(28.0);
        assert!(column.starts_with("M98.4 146 L98.4 "));
        assert!(column.contains(&meniscus[meniscus.find('Q').unwrap()..]));
        assert!(meniscus.starts_with("M98.4 "));
        assert!(meniscus.ends_with(" 101.6 99.2"));
    }
}
