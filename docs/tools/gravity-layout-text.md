# Gravity mold layout messages

The Moldability library's gravity mold layout uses 15 stable English catalog
ids under `layout_cast.*` (CamCraftLabs#711). They cover choke, runner, basin
and vent notes; riser and ingate labels; and errors for layout convergence,
gate placement, riser sizing, shrinkage and crucible settings.

Generate a plan from the repository's public example:

```sh
cargo run --locked -p mold -- make data/mold/parts/thick.brep.json --process gravity-permanent --material aluminium-a356 --part-body thick --out /tmp/gravity-mold.json
```

The plan includes the choke area in square millimetres and square inches, the
runner and ingate dimensions, the basin dimensions and the existing warning
that vent depth is our own choice. Review the plan and the report before use.

The texts live in `crates/mold/src/catalog/en/h_to_l.rs`. Named placeholders
must remain in a reviewed translation. The catalog preserves English wording,
numeric precision and the layout calculations. Unknown or missing languages
fall back to English. This change adds no translated language; other casting
modules, native translation review and host locale selection remain under #711.
