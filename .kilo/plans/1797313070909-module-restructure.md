# Module restructure — Sycamore components, one per file; modules ≤ 10 objects

## Goal
Restructure `ui/src/` so that:
- Every Sycamore `#[component]` lives in its **own module**, component function at the **top of the file after imports**, each module **< 100 LOC**.
- Every module holds **5–10 objects** (structs/enums + their impl blocks, plus free functions) as a **soft max**.
- Zero runtime/styling change: all CSS class names, public names, and behaviour are preserved.
- Tests pass; `cargo check`, `cargo test`, `cargo fmt --check`, wasm target check, and `cargo sycamore build --release` all green.

## Constraints (decisions already made)
- `5–10` is a **soft maximum**, not a hard rule. Single-entity domain modules (one struct/enum + impls) and single-component modules are acceptable even below 5 objects, because C1 and C2 directly conflict if every module is forced into 5–10.
- Each Sycamore component goes **at the top of its file, after imports**.
- `styles.css` is untouched — all class names preserved.

## Violations today (source of truth from codebase)
| Module | LOC | Objects ≈ | Components | Problem |
|---|---|---|---|---|
| `animations.rs` | 363 | ~12 | — | C1 (>10) |
| `equipments.rs` | 58 | 4 | Calorimeter, Thermometer, Stirrer | C2 (3 components in one module) |
| `experiment.rs` | 241 | 1 | Experiment | C2 (component is 223 LOC) |
| `experiment/model.rs` | 258 | ~18 | — | C1 (>10) |
| `experiment/variables.rs` | 60 | 3 | VariableListItem, VariablesView | C2 (2 components, one module) |
| `experiment/variable/scale.rs` | 159 | 4 | Scale | C2 (component is 130 LOC) |
| `skeleton.rs` | 779 | ~18 | SetupPage, ExperimentPage, Skeleton | C1 (>10), C2 (SetupPage ≈ 331 LOC) |

Already compliant: `components/header.rs`, `variable/reaction.rs`, `variable/temperature.rs`, `variable/concentration.rs`, `variable/mod.rs`, `views/results.rs` component body.

## Target tree (`ui/src/`)

```
lib.rs          # mod declarations only (re-export public items)
main.rs         # app_start, main

animations/
  mod.rs        # Frozen, Frame+impl, FrameHandle, show_dialog, format_time, mercury_y, sim_from_params
  sim.rs        # FIXED_DT, MAX_CATCH_UP_S, SPEED, SAMPLE_INTERVAL_S, advance, read_stopwatch

components/
  mod.rs
  header.rs     # Header

equipments/
  mod.rs        # re-exports
  calorimeter.rs# Calorimeter
  thermometer.rs# ThermometerProps + Thermometer
  stirrer.rs    # Stirrer

experiment/
  mod.rs        # re-exports incl. Experiment, show_dialog
  model/
    mod.rs      # 8 consts + re-exports
    preset.rs   # ReactionPreset + impl
    params.rs   # Role, Variable, Params + impls
    readings.rs # CurvePoint, Readings + impl
  run/
    mod.rs
    experiment.rs# Experiment orchestrator (<100 LOC)
    apparatus.rs# Apparatus SVG + sub-readouts (<100 LOC)
    stopwatch.rs# StopwatchReadout component (<100 LOC)
    temp_readout.rs# TemperatureReadout component (<100 LOC)
    stop_dialog.rs# StopDialog component (<100 LOC)
  variables/
    mod.rs
    list.rs     # role_label + VariableListItem component
    view.rs     # VariablesView component
  variable/
    mod.rs      # role_section + VariableModal component
    reaction.rs # Reaction component
    temperature.rs# Temperature component
    concentration.rs# Concentration component
    scale/
      mod.rs    # RULER_WIDTH, snap_value, ticks + re-export Scale
      view.rs   # Scale orchestrator component (<100 LOC)
      ruler.rs  # Ruler helper component (<100 LOC)
      stepper.rs# Stepper helper component (<100 LOC)

views/
  mod.rs
  results/
    mod.rs
    view.rs     # ResultsView component (~62 LOC)
    chart.rs    # chart free function

skeleton/
  mod.rs        # Phase, Piece, Skeleton + re-exports
  equipment.rs  # Equipment + impl, svg_image
  elements.rs   # Element + impl, mix_for_reaction (+ tests)
  dnd.rs        # part_class, check_add, reaction_of, add_to_hand, add_equipment_to_hand,
                # add_to_calorimeter, return_to_hand, drop_targets_hand, set_hand_over (+ tests)
  setup/
    mod.rs
    page.rs     # SetupPage orchestrator component (<100 LOC)
    shop.rs     # Shop section component (<100 LOC)
    apparatus.rs# backdrop + pour group (<100 LOC)
    chip.rs     # ContentChip helper component (<100 LOC)
  experiment_page.rs# ExperimentPage component (~50 LOC)
```

## Rules for the implementer
1. **Component at top**: In every new component file, place the `#[component] pub fn ...` function immediately after the `use` statements (and any `const`/`type` aliases it needs). Helpers below it.
2. **File cap**: Aim < 100 LOC per component file; if a component naturally exceeds it, split it into sub-components rather than leaving one big file.
3. **Object cap**: 5–10 objects per logic module is a soft target; domain modules with 1–4 objects are fine.
4. **Preserve visibility**: keep `pub`/`pub(crate)` exactly as today so `lib.rs`, `main.rs`, and cross-module calls compile unchanged.
5. **Keep tests colocated**: move `#[cfg(test)]` blocks with the entity they test (`elements.rs`, `dnd.rs`, `model/*`, `animations/*`).
6. **Preserve the shop-equipment change**: the unstaged diff adding `add_equipment_to_hand`, `equipments` signal, second `shop_grid`, and `from_card_id` on `Equipment` stays intact.
7. **CSS untouched**: do not rename or remove any class in `styles.css`; components reference classes only.

## Migration order (do not break the build mid-way)
1. `lib.rs` — add new module declarations incrementally; keep old ones until consumers move.
2. `animations/` — split `animations.rs` → `mod.rs` + `sim.rs`; update `lib.rs` and `experiment.rs` imports.
3. `equipments/` — split into 3 files; update `lib.rs` / `skeleton.rs`.
4. `experiment/model/` — split `model.rs` into `preset.rs`/`params.rs`/`readings.rs`.
5. `experiment/variable/` — split `scale.rs` into `scale/mod.rs` + `view.rs` + `ruler.rs` + `stepper.rs`.
6. `experiment/variables.rs` → `variables/{list,view}.rs`.
7. `experiment.rs` → `experiment/run/{experiment,apparatus,stopwatch,temp_readout,stop_dialog}.rs`.
8. `skeleton.rs` — split into `skeleton/{equipment,elements,dnd,setup/{page,shop,apparatus,chip},experiment_page}.rs` + top-level `skeleton/mod.rs`.
9. `views/results.rs` → `views/results/{view,chart}.rs`.
10. Fix `lib.rs`/`main.rs` imports last; delete old monolith files.

## Validation
- `cargo check`
- `cargo test`
- `cargo fmt --check`
- `cargo check --target wasm32-unknown-unknown`
- `cargo sycamore build --release --manifest-path ui/Cargo.toml`
- Per-module audit: count objects (<=10 soft) and LOC (<100 for component modules).

## Rollout
Do not commit unless the user explicitly asks. Create a plan file only; no source edits in this step.
