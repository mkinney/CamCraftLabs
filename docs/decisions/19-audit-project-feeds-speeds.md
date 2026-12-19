---
issue: 19
summary: "audit_project third set: tool rpm, feed and flute count checked against the published spindle-speed-feed relation, operation feeds above zero, stepover above the tool diameter; no value-range tables (none cited), no setting rules (absent post follows the document)"
---

## CamCraftLabs#19 - audit_project third set: feeds and speeds data, stepover

**Decided.** Four rules in `speeds.rs`: `PRJ-FS-01` (a spinning tool with no usable `rpm` or `feed`), `PRJ-FS-02` (a fluted milling tool with no flute count), `PRJ-FS-03` (an operation `feed` or `plunge_feed` of zero, below zero or not a number) and `PRJ-OPS-03` (a `stepover` above the tool diameter, for the operation kinds that carry a stepover). `PRJ-FS-01` and `-02` cite the record `spindle-speed-feed` of `data/formulas/formulas.jsonl` (Machinery's Handbook; Fitzpatrick): the table feed is `fz * z * n`, so each of the three values must exist. No rule compares a value with a table of "good" values.

**Why.** The owner's scope asks that each feeds-and-speeds value cites a public handbook table or the user's own tool data. The repository holds no such table (`formulas` has the relations, not ranges per material), and a page may not be invented. So this slice checks only what the published relation needs and what is plainly wrong, on the project's own data. Read from the 19 catalog projects of CamCraft main (read only, exported from `upstream/main`): all 31 tools carry `rpm`, `feed`, `diameter`; the end mills, ball noses, the taper and the thread mill carry `flutes`; probe, electrode and lathe tools have `rpm` 0 or 1, so the rules skip the kinds that `PRJ-TOOL-04` already treats as not fluted. All 19 stay clean (`CAMCRAFT_CATALOG=<dir> cargo test -p camcraft-audit --test project`). A drill or a bore has no flutes in the catalog, so `PRJ-FS-02` covers only the five kinds named in the code. `PRJ-OPS-03` uses the geometric fact that passes further apart than the cutter is wide leave a strip uncut; for a ball nose the same limit is `s <= 2R` of the record `scallop-ball-flat`.

**Dropped.**
- *Setting rules (post chosen, units, machine).* CamCraft's `SetupDef` says that an absent `post` or `machine` follows the document's (`entity.rs`), so an empty setup post is no fault. The project file holds no units and no machine travel in the entities.
- *Chip load and surface speed against ranges.* They need a handbook table per material and tool; none is in the repository. They wait for the user's own tool data (`kb`, CamCraftLabs#20) or a cited table.
- *Operation feed above the tool's `feed`.* Still dropped for the reason in the first decision file (feed mode differs by operation kind).
- *Stick-out against the deepest cut.* The depth is a reference (`top_of_model`, offset) that needs the stock and model heights resolved per setup; not done here.
- *Retract and clearance heights, ramps, air cutting, unreached areas.* They need the cached moves or geometry, not the parameters.
- *Documentation checks.* The project file has no setup sheet or run-time field.

**Cost to change.** Each rule is one function and one seeded test in `tests/speeds.rs`. The shared test fixtures (`tool()` in three test files) now carry `rpm`, `feed` and `flutes`, since a tool without them now has a finding.
