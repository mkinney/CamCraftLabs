---
issue: 19
summary: "audit_project second set: stock and setup checks and finish-before-rough order from the project's own data, bounded request line reader"
---

## CamCraftLabs#19 - audit_project second set: setup and operation order, bounded line reader

**Decided.** Four rules: `PRJ-SET-01` (operations and no stock), `PRJ-SET-02` (part outside a box stock), `PRJ-SET-03` (a setup names a stock that does not exist) and `PRJ-OPS-02` (finishing before the roughing of its pair on the same source). They live in `setup_ops.rs`. The request reader in `rpc.rs` now reads a line with `take(max + 1)` and drops the rest of a longer line without storing it.

**Why.** The project file has stock and part geometry, and every one of these checks is plain comparison on the project's own data, so no citation can be invented (same reasoning as the first set). Layout was read from the 19 catalog projects of CamCraft main (read only): a box stock is centred in x and y on its translation, and its bottom is at the translation z (`five-axis`, `indexed`); all 19 stay clean. `PRJ-SET-02` compares only a box stock and a mesh with no rotation or translation; a rotated stock (`wrapped`) is left alone rather than guessed. `PRJ-OPS-02` uses the explicit operation kinds that CamCraft names rough and finish, and the same source entity, so a multi-source project is not mixed up. The old `lines()` read buffered a whole line before the length check; a bounded reader closes the item that the first decision file left open, and a test sends a line longer than the limit and checks that the next line is still answered.

**Dropped.** Settings rules (units, post and machine, tolerances): the project file of the catalog holds a post name only in a `setup` entity and holds no units or machine travel, so there is no data to compare. Setup rules that need a WCS or probeable origin: no data either. "Too much stock" (needs a handbook figure). Duplicate `order` values (a project can hold several setups whose orders restart, and the operation does not record its setup). Drill-before-tap and spot-before-drill: the catalog's `drill` then `thread` pair has no way to tell a spot drill from a tap drill by data. Feeds and speeds, stick-out, tolerances, documentation: wait for handbook sources and a place to cite them.

**Cost to change.** Each rule is one function and one seeded test in `tests/setup_ops.rs`. Moving a project's fixtures to include a stock was the only change to existing tests (the clean fixtures now carry a stock).

## Review fixes (PR #73)

- `PRJ-SET-02` reports a part only when it fits inside none of the stocks; with several stocks a part is no longer compared against the stock of another part. If any stock is not an unrotated box, the rule stays silent (the part may belong to that stock).
- `PRJ-OPS-02` runs only when the project has at most one `setup` entity. The operation does not record its setup, so `order` of two setups cannot be compared. This matches the dropped duplicate-`order` check above.
- `PRJ-SET-03` accepts any entity with the stock's name, not only `kind == "stock"`, on purpose: a model can be the stock.
- The stock rotation is checked with the same 1e-9 tolerance as the part's, and a rotation with a non-number or a wrong length is left alone.
- The line reader decodes with `from_utf8_lossy`: invalid UTF-8 inside a JSON string becomes U+FFFD without notice (NC text passed to `audit_nc` could change), where before the server stopped with an I/O error. Kept, since not stopping is better.
- `read_line` returns a small enum (`Line`, `TooLong`, `Eof`). Tests: two stocks, two setups, low-side bounds, and an oversize line through a 16-byte `BufReader`.

## Remains for CamCraftLabs#19 (so the PR says `Refs`, not `Fixes`)

- `audit_toolpath` (waits for the cl-check pilot).
- `audit_project` areas still open: settings, WCS and travel, rest of operations (air cutting, retract heights, ramps, unreached areas), feeds and speeds with handbook citations, tool stick-out, documentation. The "Done means (added)" run is not met.
- The real run against a pull-request build of `camcraft-cli mcp`, and the pull-request watcher.
- A real CamCraft with the server added (the `prefs.json` key name must be checked in a build).
