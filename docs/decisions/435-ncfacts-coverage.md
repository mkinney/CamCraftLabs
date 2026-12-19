---
issue: 435
summary: "coverage check: 54 of the 57 listed controls are in `data/ncfacts`, the other three (agie-agievision, renishaw-okuma, num-760t) export nothing by the batch 1, 6 and 11 audits; a test pins the list, and `docs/ncfacts.md` records the standing export rule for later kg batches; the issue stays open until the kg chain opens its first batch PR"
---

## CamCraftLabs#435 - ncfacts: coverage check of the 57 kg controls

**Decided.** The issue list is complete on `main`: 54 controls are in `data/ncfacts` (batches 8-11, PRs #451-#454), and three export nothing on purpose. `agie-agievision` has only a message manual (held as a bulk list, `docs/ncfacts-audit/batch-1.md`). `renishaw-okuma` has only a probe-vendor software manual (dropped whole, clean room, `batch-6.md`). `num-760t` has only a probing-cycle manual (dropped whole, clean room, `batch-11.md`). A new test, `crates/ncfacts/tests/data_issue_435.rs`, checks every control of the issue list: it is exported, or it is one of these three with 0 facts, no file and a named audit. Before this, `num-760t` had no test. `docs/ncfacts.md` now records the standing rule of the issue: each later kg batch is exported within a day, one PR of at most 15 controls, by the kg chain.

**Still open.** Done-means item 3 (the kg chain exports each finished batch and opens the PR within a day) is a behaviour of the M5 kg chain, which is not in this repository. Nothing here shows that the chain does it yet, so this PR says `Refs #435`, not `Fixes`. The owner closes the issue once the chain has opened its first batch PR.

**Why.** The batch PRs said "Refs", so the issue stayed open after the last batch merged. Without a test, a later re-export could drop a control without any failure. The standing rule was only in the issue body.

**Dropped.** A `num-760t.jsonl` file with no lines: the loader and the pinned-count test work per file, and the batch 1 and 6 empty controls have no file either.

**Cost to change.** If a later audit exports facts for one of the three controls, move it from `EXPORTS_NOTHING` to the pinned counts of that batch's `data_batch_<n>.rs`.
