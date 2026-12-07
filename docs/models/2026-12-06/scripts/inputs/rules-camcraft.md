# Review rules - NeoTech/Camcraft (extract of AGENTS.md and docs/process/*.md)

## Severity tags (docs/process/review.md, .claude/agents/PR-reviewer.md)
- Each finding has one tag: `BLOCKER` (the PR does not merge with it), `SHOULD-FIX`
  (a defect or a risk that does not block), `NIT` (small; the author decides).
- Only a `BLOCKER` is a change request. A review with only SHOULD-FIX/NIT findings is clean.
- Each finding says: what is wrong; why (the rule by name, or the scenario with input
  and result); the proposed fix. Give `path:line` on the head.

## Prime Directive: never crash, never gouge (AGENTS.md)
- Output is correct or visibly refused with a diagnostic. A silent wrong answer is the worst failure.
- `unwrap()`, `expect()`, `panic!()` are forbidden outside tests and `#[cold]` unreachable arms.
- Degenerate input gives a clean error, not a crash or hang. Validate early (at command creation).
- A result that a collision check or simulation finds unsafe must block the post.
- Prefer recoverable states; mark partial results "incomplete", never emit a subtly wrong path.
- Log diagnostics; never hide them. A leak is a critical bug.
- Safety floor: work that can change posted G-code, a collision or gouge check, stock
  simulation or geometry gets the stricter review level.

## Code placement and layering (docs/process/code.md)
- Everything is a command: a UI state change is an undoable command, never a direct field write.
  A user-facing command also ships its MCP tool (or a named follow-up issue).
- Layers are strict: ui -> app -> flecs. UI panels/widgets/dialogs use no `sys_*` or world-level calls.
- Schema components (`#[derive(Component)]` structs and their CPOD decls) are in
  `crates/app/src/schema.rs`. Other app modules declare no components.
- `app` holds the document only: new code in `crates/app/src` must touch the ECS world, the
  project file, a command, MCP or the CLI. Domain-only code goes in the crate that owns it.
- One concern per subcrate; cross-domain calls go through the crate API.
- No new `camcraft-*` dependency edge without a `docs/decisions/` entry in the same PR.
- 400-line files: no source file grows past about 400 lines (post scripts exempt).
- Builds on Windows, Linux and macOS from one source. Neutral naming (no "hsmworks" identifiers).
- Each module has a one-line provenance comment. Clean room: nothing derived from HSMWorks.

## Tests (docs/process/testing.md, review.md)
- A change is proved by pinning tests: tests that go red when the fix is taken back.
  The reviewer may break the changed logic (a named mutation) and expect a named test to go red.
- A test lives with the code it tests, in the lowest crate that provides its imports.
- New integration tests join an existing directory suite (`tests/<suite>/<submod>.rs`);
  a new top-level test binary needs a one-line reason in the PR body.
- A test that starts red uses the known-fail marker, never a plain `#[ignore]`.
- A PR never changes a snapshot PNG (pixel snapshots are release-lane).

## PR body, changelog, scope (docs/process/pull-requests.md, issues.md)
- The body says what changed, the readings, the pinning tests, what was not exercised,
  a `Changelog:` line (the row text, or `none`), the `Agent:` line of the author agent,
  and ends with `Fixes #N` (`Refs #N` for partial work, which does not close the issue).
- Changelog: each PR that changes behaviour has its row text in the `Changelog:` line;
  the row is written into CHANGELOG.md at the cut, not on the issue branch.
- A UI PR has before and after screenshots.
- Each decision taken unattended is recorded in `docs/decisions/<issue>-<slug>.md`
  (what was chosen, why, what was dropped).
- Text on GitHub is ASD-STE100 Simplified Technical English.
- Process files (AGENTS.md, docs/process/, .claude/agents/, .claude/skills/, xtask/, ...)
  change only with `Process change: yes` and the maintainer's order.
