---
issue: 20
summary: "refs and formulas part 1: 106 confirmed open-access citations, 5 formula facts with a property-tested crate, a harness against CamCraft's own functions"
---

## CamCraftLabs#20 - References and formula facts as data, part 1

**Decided.** Part 1 publishes data and a check, not tools:

- `data/refs/refs.jsonl`: 106 open-access citations (fields and rules in [docs/refs.md](../refs.md)). A record needs a DOI or an arXiv id, and its title must be confirmed against doi.org or arXiv metadata. The title, authors, year, type and publisher written are the metadata's, never a private catalogue's. `url` is only the DOI or arXiv landing page. `used_by` lists the CamCraft files whose provenance comment cites the record, found by search in a clone of CamCraft `main` (`be2be51`).
- `data/formulas/formulas.jsonl`: five formulas, chosen as the best-sourced ones that each map onto a CamCraft function: scallop height, engagement angle, mean chip thickness, chord sagitta, and spindle speed with table feed. Each record has our own notation, variables with units, valid range, properties, source with PDF page, and the CamCraft functions. Closed sources are citation only (`ref: null`, `open_access: false`).
- `crates/formulas`: the five formulas as plain functions that return `Result` (no dependencies), with property tests (round trips, anchors, monotone ranges, bounds) over a fixed low-discrepancy sweep. A data test checks both JSONL files: required fields, public URLs only, no private paths or library fields, and that each formula id matches the crate.
- `harness/camcraft-oracle`: its own Cargo workspace that depends on `crates/formulas` and on CamCraft's `tools`, `motion` and `geometry` crates by path, in a read-only clone in the gitignored `scratch/` (`harness/run.sh` makes the clone). It calls CamCraft's own functions and reports the largest relative difference per formula ([results](../../harness/camcraft-oracle/results.md)): 4 of 5 agree within 1e-9. `scallop_stepover` differs: it uses `sqrt(8 r tol)` (an approximation of the exact law), so its cusp is always above the tolerance (+0.5% at tol/r = 0.01, +5.6% at 0.1). This is reported here, not filed on CamCraft.

**Why.** Confirming each title against the identifier's own metadata catches weak catalogue entries: garbled titles and DOIs taken from a page that belong to a cited paper (two such: an erratum and a paper by other authors). Path dependencies call the real CamCraft code with no copy and no change, and they build in about a minute. A sweep with the worst input printed gives evidence that a reviewer can reproduce. Writing the stated properties as tests found one error in our own record before publishing: the mean chip thickness is not monotone in the angle (it peaks where tan(phi/2) = phi, about 133.6 degrees).

**Dropped.**
- Records without a DOI or arXiv id: no confirmation route in part 1. The only exception is the scallop source, whose DOI a DataCite title search found and doi.org confirmed.
- Author copies of closed papers: their licence is unclear.
- An arXiv paper whose name contains "Fusion" but is not related to Autodesk: left out as a precaution.
- Candidate formulas: Z-level stepdown on a slope (derived from the scallop law, not stated directly in its source) and constant-area thread infeed (a proportional rule from a vendor guide), the two weakly sourced ones; chip thinning, Kienzle force, power and thread depth wait for part 2.
- A proptest dependency: a fixed sweep is enough for closed-form formulas and needs no new crate.
- Running the harness in CI: it needs a CamCraft clone and its solidcore git dependencies. It stays a manual run.

**Cost to change.** New refs or formulas are new lines in the JSONL files; the data test keeps them in shape. A new field must be added to the data test. At fold-in, `crates/formulas` moves as is; the harness becomes ordinary CamCraft tests that call the same functions without the path dependencies.

**Dependencies.** `serde_json` (dev-dependency of `crates/formulas`, tests only): it reads the JSONL files in the data test, and it is the same reader that `ncfacts` (CamCraftLabs#2) uses. No other new dependency.
