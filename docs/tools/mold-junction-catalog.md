# Casting junction finding text

`mold check` and the Moldability plugin now render CAST-JUNCTION descriptions,
measurements, locations and suggested fixes through the English mold catalog.
Run the existing casting check normally; no setting is required.

The stable `cast_junction.*` keys live in `crates/mold/src/catalog/en/a_to_e.rs`.
Unknown or missing languages use English. This change preserves the existing
L/T/X classification, acceptance limits, displayed precision and suggestions.
It introduces no translations or geometry changes.

`cargo test -p mold --test cast_junction_catalog` checks fallback and refuses
new inline display text in the junction module. `cargo test -p mold` covers
the existing synthetic casting geometries and exact finding output.

At CamCraft fold-in, bring the module, catalog entries and these tests together.
The rest of CamCraftLabs#711, including casting-part text, translations and host
language integration, remains separate work.
