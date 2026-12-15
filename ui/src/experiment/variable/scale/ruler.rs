// use sycamore::prelude::*;
//
// #[component(inline_props)]
// pub fn Ruler(
//     tick_path: String,
//     divisions: usize,
//     major_ticks: Vec<usize>,
//     min: f64,
//     max: f64,
//     step: f64,
//     decimals: usize,
//     marker_x: impl Fn() -> f64 + 'static,
//     unit: &'static str,
//     value: Signal<f64>,
// ) -> View {
//     const RULER_WIDTH: f64 = 320.0;
//     view! {
//         svg(viewBox="0 0 320 80", class="ruler-svg", "aria-hidden"="true") {
//             rect(class="ruler-track", x="0", y="38", width="320", height="14", rx="4")
//             path(class="ruler-ticks", d=tick_path)
//             Indexed(list=major_ticks, view=move |tick| {
//                 let x = tick as f64 * RULER_WIDTH / divisions as f64;
//                 let label = format!("{:.*}", decimals, min + tick as f64 * step);
//                 view! {
//                     text(class="ruler-label", x=x.to_string(), y="9", "text-anchor"="middle") {
//                         (label)
//                     }
//                 }
//             })
//             line(
//                 class="ruler-marker",
//                 x1=move || marker_x().to_string(),
//                 y1="4",
//                 x2=move || marker_x().to_string(),
//                 y2="56",
//             )
//             polygon(
//                 class="ruler-arrow",
//                 points=move || {
//                     let x = marker_x();
//                     format!("{x:.2},4 {:.2},12 {:.2},12", x - 7.0, x + 7.0)
//                 },
//             )
//             text(
//                 class="ruler-value",
//                 x=move || marker_x().clamp(20.0, 300.0).to_string(),
//                 y="74",
//                 "text-anchor"="middle",
//             ) { (move || format!("{:.*} {unit}", decimals, value.get())) }
//         }
//     }
// }
