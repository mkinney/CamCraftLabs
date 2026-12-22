# Gravity feed finding text

Gravity casting feed and melt findings use the English `feed_check.*` catalog
entries. Missing or unknown languages fall back to English. No translation is
approved by this change; plugin locale integration remains pending.

For example, generate a gravity mold and its feed/melt findings:

```sh
cargo run --locked -p mold -- make data/mold/parts/thick.brep.json --process gravity-permanent --material aluminium-a356 --part-body thick --out /tmp/gravity-feed.json
```

The catalog covers sprue orientation and taper, well size, basin depth, gating
ratios, runner extensions, riser modulus, vents, melt weight, crucible capacity
and their input errors. Wording, precision, rule thresholds and severities stay
as before. Material names, rule-table text and source citations retain their
existing data sources.

`crates/mold/tests/cast_findings_catalog.rs` compares rendered output with our
pre-migration implementation. `catalog.rs` rejects new inline prose in the
migrated module. English entries starting at `feed_check` now live in
`catalog/en/f_to_g.rs` to keep catalog files below 400 lines.
