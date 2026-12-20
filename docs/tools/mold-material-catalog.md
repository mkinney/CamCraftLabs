# Moldability material messages

Material lookup and table validation use the English `material.*` entries in
`crates/mold/src/catalog/en/m.rs`. The library, CLI and plugin callers
receive the same messages as before. Material ids, value keys, units, source
citations and numbers fill named placeholders; unknown languages use English.

Run `cargo test --locked -p mold --test material_catalog --test catalog` to
check missing values, unchecked sources, incorrect units and unknown families,
and to check catalog coverage and placeholder contracts.

This is one part of #711. Other files in the catalog test's remaining list still
need migration. No translated catalog or material rule is added here.
