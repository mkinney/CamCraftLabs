# One file per entry

Two pull requests that each add a rule, a decision and a changelog entry must merge in either order with no conflict (CamCraftLabs#695). So a PR adds files of its own, and no line to a list that other PRs also edit.

| You add | Write | Collected by |
|---|---|---|
| a decision | `docs/decisions/<issue>-<slug>.md`, its index line as `summary` in the front matter | `scripts/layout/decisions.py` prints the index |
| a changelog entry | `crates/<plugin>/changelog.d/<issue>-<slug>.md`, list entries (`- ...`) only | `scripts/layout/changelog.py` at the release |
| a rule | `data/mold/rules/<RULE>.json` or `data/machinability/rules/<RULE>.json` | the crate's `build.rs` |
| a source or an open question (mold) | `data/mold/sources/<id>.json`, `data/mold/open_questions/<ID>.json` | `build.rs` |
| the sketch of a rule | `data/<tool>/pictures/<RULE>.svg` | `build.rs` |
| the check of a rule | `crates/<mold or machinability>/src/checks/<name>.rs` with `pub fn run(p: &Part) -> Result<Vec<Hit>, String>` | `build.rs` |
| the text of a rule in the guide | `docs/mold-rules/<RULE>.md` or `docs/machinability-rules/<RULE>.md` | read in the folder |

In a rule file:

- `processes` (mold) names the processes of the rule. `processes.json` has no list of rules.
- `part_check: true` (mold) puts the rule in the "what was checked" list and in the MCP tool's text. It needs a sketch and a seeded case.
- `seeded_by` names the test file that seeds the rule, when no part of `expected.json` fires it.
- A rule whose pages nobody has read yet has `source_checked: false` and says why: `pages_open` (machinability), or an open question in `open` that needs a source (mold).

Write no test that counts the rules: two PRs that both change 25 to 26 merge without a conflict and are then wrong.

A check that needs the result of another check, and a new setting (CLI option, MCP field, dialog field), still change shared code.

The README of a plugin's release (`release/*/repo/README.md`) explains the rules of the released version. A new rule needs no row there until its release; its changelog fragment names it.

## At a release

```sh
python3 scripts/layout/changelog.py crates/moldability-plugin                                        # what waits
python3 scripts/layout/changelog.py crates/moldability-plugin --release 0.2.0 --date 2026-12-20      # write the section
```

The second command writes the section in `CHANGELOG.md` and deletes the fragments.

A new plugin needs no list entry: `changelog.py --check` checks every crate with a `CHANGELOG.md` or a `changelog.d/`. Until its first release a new plugin has only `changelog.d/`. Do not write its `CHANGELOG.md` by hand, because two PRs of the plugin would both create it. The first `--release` writes the file. Add the rows of the new rules to the release README in the same PR.

## Moving an open branch to this layout

Split the branch first, then merge `main`. Both sides then have the same new files:

```sh
git fetch origin
split=$(git log --first-parent --format=%H --diff-filter=A -1 origin/main -- scripts/layout/split_shared.py)
git merge "$split^1"                                        # main just before the split, solve conflicts as before
git checkout "$split" -- scripts/layout                     # the tools
python3 scripts/layout/split_shared.py                      # this branch's entries become files
git add -A && git commit -m "Move to one file per entry (Refs #695)"
git merge origin/main
```

The script changes nothing when two entries would get one file name, or when a file is there with other text: it names them. Change the first words of your entry, or keep one of the two texts, and run it again.

The rule, source, decision and changelog files then merge clean. What still conflicts is the code and the text that the files replace. Take the side of `main` for these, and move the branch's entry:

| Conflict in | The branch's entry goes to |
|---|---|
| the `SKETCHES` list of `pictures.rs` (machinability) or of the mold crate | nothing: the `.svg` file is enough |
| `hit::PART_RULES` (mold) | `part_check: true` in the rule's file |
| the `by_setting` list of `crates/machinability/tests/parts.rs` | `seeded_by` in the rule's file; a path from `tests/`, so `../src/<name>_tests.rs` also works |
| a list of rules with unread pages in `tests/sources.rs` (`PAGES_NOT_YET_READ`, `NOT_READ`) | `pages_open` (machinability) or `open` (mold) in the rule's file |
| a test that counts rules, or the checklist tests of `tests/sources.rs` | nothing: they are gone |
| the source checklist and the rule tables of the guides | nothing: the rule's file has the books, the pages and `source_checked` |

In `analysis.rs` and `check.rs` keep the `checks::run` call of `main` and the branch's own call, and drop the old call of `waste::check` or `core_pins::check`: `checks::run` runs them, so keeping it runs the check twice. The branch's own call can also become a file in `checks/`.
