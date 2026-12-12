# Makmal Termokimia

A single-page thermochemistry lab built from the `amali-bandul` UI shell. The
apparatus is a calorimeter instead of a pendulum; the simulation comes from the
`amalimu` engine's `thermochem` module.

## Layout

- `ui/` — Sycamore 0.9 binary, cargo-sycamore target, CSS, PWA templates.
- `ui/src/experiment/` — reaction presets, params, readings and the variable
  modals.
- `ui/src/animations.rs` — fixed 60 Hz stepping, device probes and the frame
  loop. Time runs at 4× wall clock so a 90 s reaction is watched in ~22 s.

The experiment: assemble the calorimeter, pick a reaction / initial temperature
/ concentration, start the run, stop when the temperature has peaked (or dipped),
confirm the reading, then compare trials in the results table and plot.

## Commands

```bash
cargo fmt --check
cargo test
cargo check --target wasm32-unknown-unknown
cargo sycamore serve --manifest-path ui/Cargo.toml
cargo sycamore build --release --manifest-path ui/Cargo.toml
```

`ui/build.rs` renders `ui/public/index.html`, `manifest.json` and `sw.js` from
`ui/templates/` at build time. The service worker cache name is derived from the
`ui` crate version.

## Reaction presets

| Reaction | Type | Apparent ΔT |
|---|---|---|
| NaOH(s) + H2O | exothermic | +13 °C |
| NH4Cl(s) + H2O | endothermic | −3 °C |
| HCl + NaOH | exothermic | +0.7 °C |
| NaHCO3 + HCl | endothermic | −0.6 °C |

Enthalpies follow the values in `amalimu/engine/examples/exoendothermic.rs`;
Arrhenius prefactors are apparent values tuned so each run lasts tens of seconds
instead of finishing instantly.

## Deployment

`.github/workflows/pages.yml` builds on every push to `main` and publishes
`ui/dist/public` to GitHub Pages at `/amali-termokimia/`.
