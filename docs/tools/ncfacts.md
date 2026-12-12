# ncfacts

[All tools](../../README.md#utilities)

Facts are in `data/ncfacts/<control>.jsonl`, one fact for each line, for 96 controls. Each fact has a key (control, subject, qualifier, predicate), a value, a short note in our own words, the source document and page, and a `trust` level (`page-checked`, `independent-extraction-agrees` or `machine-confirmed`). The format is in [`docs/ncfacts.md`](../ncfacts.md), the schema in [`schema/ncfacts-v1.schema.json`](../../schema/ncfacts-v1.schema.json), and the audit of the batches in [`docs/ncfacts-audit.md`](../ncfacts-audit.md). The Rust crate `ncfacts` loads, validates, merges and queries the files (`cargo test -p ncfacts`). A machine owner adds a `machine-confirmed` result as described in [`docs/ncfacts-contributing.md`](../ncfacts-contributing.md). Remains: more controls (CamCraftLabs#2).
