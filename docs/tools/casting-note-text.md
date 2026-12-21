# Casting note messages

The Moldability plugin and `mold check` use the English catalog for shrinkage,
machining-stock, coating and dry-mold notes (CamCraftLabs#711).

Check the repository's public casting example:

```sh
cargo run --locked -p mold -- check data/mold/parts/thick.brep.json --process gravity-permanent --material aluminium-a356
```

The report includes `CAST-SHRINK`, `CAST-MACHINING`, `CAST-COAT` and `CAST-DRY`
notes, with the existing numeric precision and source citations. To see unknown
pour and preheat values reported explicitly, use `--process zamak-gravity
--material zamak-3` instead.

The 12 stable `cast_note.*` ids are in
`crates/mold/src/catalog/en/a_to_g.rs`. Named placeholders must survive a
reviewed translation. Missing or unknown languages fall back to English.
`crates/mold/tests/catalog.rs` now guards `cast_notes.rs` against inline text.

Other casting modules and shared rule/data text still need catalog migration.
Reviewed translations and SolidCraft locale selection remain pending under #711.
