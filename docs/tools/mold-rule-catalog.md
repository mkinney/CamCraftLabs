# Mold rule-table messages

`mold check` and Moldability now read rule-table errors and citation labels
from the shared English catalog. To check a part, use the existing command:

```sh
cargo run -p mold -- check data/mold/parts/draft.brep.json
```

Rule ids, source text, checked-page labels, diagnostic order and page-number
formatting retain their existing meaning. Unknown languages fall back to English.
No translated catalog or host locale integration is added here.

Contributor check:

```sh
cargo test -p mold --test rules_catalog --test catalog --test sources
```

The `rules.*` catalog entries carry the diagnostics; citation metadata markers
remain in code. A dedicated guard rejects new display text in `rules.rs` without
editing the shared pending-file list. That list still includes `rules.rs` because
its metadata literals resemble text. Carry the lookup calls, entries and tests
together into CamCraft's mold crate; no dependency is added.

Refs CamCraftLabs#711. Casting-junction and casting-part messages, other pending
extractions, translated catalogs and host language integration remain on that issue.
