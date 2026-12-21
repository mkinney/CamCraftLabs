# Mold mesh error texts

The mesh library used by `mold fit` reads its five error messages through the
Moldability catalog (`crates/mold/src/catalog/en/m.rs`, `mesh.*`). This includes
an invalid pull direction, empty geometry, invalid reader JSON and an invalid
vertex index. English wording stays the same. Reader parser details are inserted
as `{error}` and vertex indices as `{index}`; a translation must keep those
placeholders. JSON keys, geometry and the checks themselves do not change.

The catalog uses the same selected language as the Machinability texts and
falls back to English when a translation is missing. English is currently the
only Moldability catalog. This is part of #711; it does not supply translations
or finish migrating the rest of the crate.

Run the catalog and mesh checks with:

```sh
cargo test --locked -p mold --test catalog --test mesh
```

The catalog tests reject message literals reintroduced in `mesh.rs`, missing
catalog entries and unused entries. Mesh tests exercise the errors with invalid
inputs and check that the parser diagnostic and vertex index are retained.
