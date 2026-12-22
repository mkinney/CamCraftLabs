---
issue: 711
summary: "Collect independent English catalog fragments and preserve casting-part message keys"
---

## CamCraftLabs#711 - Casting-part catalog fragments

**Decided.** Casting-part display text uses stable `cast_part.*` keys in its own
English Rust fragment. Every Rust file in `crates/mold/src/catalog/en/` exports
`ENTRIES` and is collected automatically by the build. The combined static table
is sorted by UTF-8 key bytes at compile time; existing catalog validation rejects
duplicate ids. Lookup and fallback retain the existing binary-search interface.

**Why.** Translators depend on ids and placeholders. Independent fragments avoid
another shared registry during concurrent text migrations. Baseline regressions
preserve existing wording, precision, citations and suggestions. The strings are
our existing wording; no new source or dependency is introduced.

**Dropped.** Adding casting entries to the shared alphabetical table would make
concurrent migrations edit the same list. Runtime parsing or sorting would add
startup work to plugin calls. This change keeps the compiled static catalog.

**Cost to change.** A future format must preserve ids/placeholders or migrate
translations and update the collector and catalog tests. The casting check's
acceptance rules and geometry are unchanged. Fold-in carries the collector,
ordering helper, fragment and regressions into CamCraft's mold checker; the
maintainer decides its destination. Native review and host locale integration
remain separate work under CamCraftLabs#711.

The collected catalog uses a stable bottom-up merge sort in const evaluation,
with O(N log N) comparisons and an N-entry scratch array. Fragment filenames
need not follow key order. A 2,048-entry misplaced-key const regression keeps
compilation under the default long-running-const-evaluation lint budget.
