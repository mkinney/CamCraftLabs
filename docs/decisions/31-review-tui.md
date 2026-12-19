---
issue: 31
summary: "review-card evidence cards (output diff, risk class A/B, checks, reviews) and a ratatui TUI whose sign, hold and ask are dry runs only"
---

## CamCraftLabs#31 - review-card evidence cards and a dry-run TUI

**Decided.**
- Two crates: `review-card` (library and CLI that builds a card) and `review-tui` (ratatui front end over the cards). The card is JSON (`card.json`) plus diff files, in `<out>/pr-<N>/<full head sha>/`; a card for a head that exists is not built again (`--force` builds it again). A head must be the full 40-digit sha, because a `Maintainer:` line counts for an exact head.
- The machine outputs come from `scripts/collect.sh`: it reads CamCraft with `git archive` only (no checkout, no HEAD change), posts each catalog case with the `camcraft-cli` of that revision (`camcraft-cli script build.camscript` from the case directory, the run line of CamCraft's catalog README), and copies the committed golden files. The card compares the output tree of `main` with the tree of the PR head. A refusal case keeps its `camcraft-cli: ` stderr lines, as in the catalog's own `refusal.txt`. Committed programs are deleted before a run, so a case that stops posting shows as `removed`, not as stale-identical.
- The unit of a card entry is one output file (a case's program, a refusal text, or a golden), not one operation inside a program: the files are what CamCraft pins byte for byte. Each entry is identical, changed, added or removed, with the lines added and removed and a unified diff file.
- Risk class (information only): A when every program and golden is byte-identical (a different refusal text alone is still A); B when a program or golden changed, appeared or disappeared.
- Check results: nc-lint runs as a library over the changed or added programs, with the family table of the nc-lint lane (`lane/families.toml`). A program whose family has no rule set is counted as "without a rule set", not as a pass. `cl-check` and the formula checks are listed as `not-run` with the reason; they are never shown as a pass.
- Reviews: read from `gh pr view --json ...`. A review counts for the head when its first line is `<!-- pr-reviewer: <full head sha> -->` of that head (CamCraft's review law). The card says that the authors are not checked against the collaborator list.
- The TUI reads the card cache. Queue order: class A first, then the oldest PR, then the number. Keys follow the issue (`j`/`k`, `/`, `Enter`, `d`, `v`, `s`, `h`, `a`), plus `space` to mark class A PRs and `S` to sign all marked PRs with one confirmation (class B cannot be marked).
- Sign, hold and ask have one implementation, `post::dry_run`, which returns the lines a post would send. There is no live-post code at all in this repository: live posting is a later change, when the maintainer adopts the tool. The sign line is `Maintainer: #<PR> · <full head sha> · approve · "<words>" · <UTC date>`; a bad input is refused before the confirmation, and nothing is recorded before `y`. The lines are printed on stdout when the TUI ends, so a recording shows them.
- Dependencies: `ratatui` (the terminal UI, with its crossterm backend re-exported, so there is no second dependency), and `serde` and `serde_json` (already used by `cl-check`). No new date crate: the UTC date uses the civil-calendar algorithm of H. Hinnant, 30 lines. The line diff is our own LCS (CLRS 15.4).

**Why.** The maintainer's question is "does this change what the machine does, and is it right?". A byte comparison of what CamCraft posts on `main` and on the head answers the first half without reading code; class A PRs can be signed in a batch. Reading CamCraft with `git archive` follows the rule that CamCraft's checkout is read-only. Keeping the dry run as the only code path means a test can prove that nothing is sent. The TUI logic has no terminal in it (keys in, state out), so tests drive it and draw it into ratatui's test buffer.

**Dropped.**
- Driving CamCraft through `camcraft-cli mcp` (JSON-RPC over stdio): the catalog's own cases are scripts, and `script` runs them through the same undoable verbs. An MCP driver would add a JSON-RPC client for no change in the output.
- A diff per operation inside a program: the posted files of the different controls share no operation boundary that a generic tool can rely on; the file diff is exact and the diff text shows which block changed.
- A `gh`-calling TUI or a live `gh pr comment`: not before adoption (see above). The `gh` calls that fill the card are a separate, read-only step.
- A crate for the diff (`similar`) or for time (`chrono`, `time`): small enough to write, and fewer dependencies for CamCraft's maintainer to decide.

**Cost to change.** Live posting adds one function next to `dry_run` and a flag in `main`; the sign line and the confirmation stay. A different risk rule changes `card::risk` and its tests. A new check adds a `CheckResult` in `build`. The card has `schema: 1`; a change of its fields raises it.
