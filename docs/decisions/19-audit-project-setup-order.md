## CamCraftLabs#19 - audit_project second set: setup and operation order, bounded line reader

**Decided.** Four rules: `PRJ-SET-01` (operations and no stock), `PRJ-SET-02` (part outside a box stock), `PRJ-SET-03` (a setup names a stock that does not exist) and `PRJ-OPS-02` (finishing before the roughing of its pair on the same source). They live in `setup_ops.rs`. The request reader in `rpc.rs` now reads a line with `take(max + 1)` and drops the rest of a longer line without storing it.

**Why.** The project file has stock and part geometry, and every one of these checks is plain comparison on the project's own data, so no citation can be invented (same reasoning as the first set). Layout was read from the 19 catalog projects of CamCraft main (read only): a box stock is centred in x and y on its translation, and its bottom is at the translation z (`five-axis`, `indexed`); all 19 stay clean. `PRJ-SET-02` compares only a box stock and a mesh with no rotation or translation; a rotated stock (`wrapped`) is left alone rather than guessed. `PRJ-OPS-02` uses the explicit operation kinds that CamCraft names rough and finish, and the same source entity, so a multi-source project is not mixed up. The old `lines()` read buffered a whole line before the length check; a bounded reader closes the item that the first decision file left open, and a test sends a line longer than the limit and checks that the next line is still answered.

**Dropped.** Settings rules (units, post and machine, tolerances): the project file of the catalog holds a post name only in a `setup` entity and holds no units or machine travel, so there is no data to compare. Setup rules that need a WCS or probeable origin: no data either. "Too much stock" (needs a handbook figure). Duplicate `order` values (a project can hold several setups whose orders restart, and the operation does not record its setup). Drill-before-tap and spot-before-drill: the catalog's `drill` then `thread` pair has no way to tell a spot drill from a tap drill by data. Feeds and speeds, stick-out, tolerances, documentation: wait for handbook sources and a place to cite them.

**Cost to change.** Each rule is one function and one seeded test in `tests/setup_ops.rs`. Moving a project's fixtures to include a stock was the only change to existing tests (the clean fixtures now carry a stock).

## Remains for CamCraftLabs#19 (so the PR says `Refs`, not `Fixes`)

- `audit_toolpath` (waits for the cl-check pilot).
- `audit_project` areas still open: settings, WCS and travel, rest of operations (air cutting, retract heights, ramps, unreached areas), feeds and speeds with handbook citations, tool stick-out, documentation. The "Done means (added)" run is not met.
- The real run against a pull-request build of `camcraft-cli mcp`, and the pull-request watcher.
- A real CamCraft with the server added (the `prefs.json` key name must be checked in a build).
