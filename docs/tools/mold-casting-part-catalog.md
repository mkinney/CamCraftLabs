# Casting-part messages

The casting-part check uses stable English catalog keys for draft, cored holes,
minimum walls, value qualifiers and citations. The messages appear in the existing
CLI, browser, plugin and library reports:

```sh
cargo run --locked -p mold -- check data/mold/parts/draft.brep.json \
  --process gravity-permanent --material aluminium-a356
```

The `cast_part.*` entries live in
`crates/mold/src/catalog/en/cast_part.rs`. Placeholders carry already formatted
measurements, face lists and data-table values. Unknown or missing languages use
English. This extraction preserves the existing checks and English wording; it
does not approve translations or change the host language API.

Each Rust file in `src/catalog/en/` exports `ENTRIES`. The build collects the
files automatically; the combined catalog is sorted at compile time before its
binary-search lookup. A stable bottom-up merge sort keeps compile-time work
bounded by O(N log N) comparisons even when filenames and keys sort differently. The catalog tests reject duplicate keys, missing texts,
unfilled placeholders and unused entries. A new fragment needs no registry line.
Catalog files contain our wording, not copied source passages.

`tests/cast_part_catalog.rs` compares findings against baseline English output
from the original implementation, exercises value/citation formatting, checks
fallback and refuses inline display text in `cast_part.rs`. The shared guard
also checks this module because its `tests/catalog_pending/cast_part.rs.txt`
exemption has been removed.

For CamCraft fold-in, carry the fragment collector, compile-time ordering helper,
catalog entries, checker changes and regressions into the crate that hosts the
mold checker. No dependency is added. Host locale integration and native-reviewed
translations remain under CamCraftLabs#711.
