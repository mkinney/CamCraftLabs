# Mold check messages in the language catalog

The `mold check` command and Moldability plugin use the same English catalog
for the errors that stop a part check, the glass-filled material bend note,
the guidance attached to an offered draft script, and material-table and
silicone-pour refusal diagnostics. Run the existing command
on a BREP file, for example:

```sh
cargo run -p mold -- check data/mold/parts/draft.brep.json
```

The messages and checks behave as before. A missing or unknown language falls
back to English. This change adds no translated content or native approval.
The host locale integration is still pending on the SolidCraft plugin API.

For contributors, the `check.*` entries are in
`crates/mold/src/catalog/en/a_to_e.rs`. Placeholder values keep their existing
formatting; the script note uses three decimals for the parting height.
The catalog test rejects user-facing sentences written directly in `check.rs`.
Its serde attribute strings remain code metadata, exempt from that test.

Check this boundary with:

```sh
cargo test -p mold --test check_catalog --test catalog
```

The remaining Moldability source files awaiting text extraction are
`cast_junction.rs`, `cast_part.rs` and `rules.rs`. The broader plugin
catalog work is tracked by CamCraftLabs#711. This message extraction adds no
dependency, format or schema change. At CamCraft fold-in, carry the lookup calls,
English entries and regression tests together.

Value-table diagnostics use `data.*` entries in the same English file. Pour and
melting temperatures retain whole-degree rounding. To check the material-table
messages and silicone refusals, run:

```sh
cargo test -p mold --test data_catalog --test data --test silicone --test catalog
```
