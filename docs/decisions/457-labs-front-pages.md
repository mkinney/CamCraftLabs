## CamCraftLabs#457 - Labs home page and README: what each tool does and its status, no number lists

**Decided.** The repository owner's request is in the issue text ([CamCraftLabs#457](https://github.com/mkinney/CamCraftLabs/issues/457)); this PR carries it out as follows.

- **Labs home page.** Each group table has three columns: Tool (link), What it does (the README row's sentence), Status. The status is still computed by the rules of [88-evaluation-site.md](88-evaluation-site.md); only the word shown changes: `partial` is shown as **pilot** (`works`, `planned` and `unknown` keep their names; `build_site.LABELS`). The "Issues and merged PRs" and "What remains" columns are gone. When the computed status leaves anything remaining and a tracked issue is open, the Status cell adds one phrase, "Work remains: open issues", which links one GitHub search: open issues whose title holds the tool's `search` words (`tools.toml`, default the row name). When something remains but no tracked issue is open (closed as not planned, or no issue data), the phrase is "Work remains: see Evidence", with no link, because the search could be empty. The tracked issue numbers, the merged PR numbers and the open items stay on the page, inside one collapsed `<details>` ("Evidence") per tool. The sentence on how status is computed moved to a footer, with the one link to the decision file.
- **README.** Two or three sentences on what Labs is, then the table "Utilities" with four columns: Tool (links its page), What it does (one sentence), Status (one word: works, pilot or planned, written by hand), Try it (the live page of a web tool, else empty). The long per-tool sections moved word for word to `docs/tools/<tool>.md`. An issue number appears only in one "Open limits" line, for a current limitation. "Words and acronyms" and "Provenance" stay, shortened. The README is at most 150 lines (a test).
- **Links.** Every relative link of the README and of `docs/tools/` resolves to a file and, for an anchor, to a heading; every link from another document into the README or `docs/tools/` too (`scripts/site/test_readme_layout.py`). The three links into old README anchors (`docs/refs.md` twice, `224-machinability-home.md`) now point at the tool pages.
- **Screenshot.** CI's `site` job uploads a full-page picture of the built index (`scripts/site/screenshot.mjs`, artifact `labs-home-screenshot`).

**Why.** The owner asked for front pages that tell a visitor what each tool does, whether it works and how to use it, with the project history on GitHub. The computed status (decision 88) is kept, so the index still cannot drift from the issues; only its display changes. A tool's evidence stays one click away on the same page, so no deploy item or page is added (the deploy limits of decision 88 are untouched).

**Dropped.**

- A separate "status evidence" page: it would need its own deploy item and folder; a collapsed block per tool needs neither.
- Renaming the computed `partial` to `pilot` in `status.py`: the rules and their tests stay as decision 88 wrote them; only the label maps.
- A search link built from issue numbers: GitHub search has no qualifier for a list of numbers. Title words find the tool's open issues, also ones filed later and not yet tracked.
- HTML anchors in the README to keep old `README.md#<tool>` links alive: they add markup back to the page; the in-repository links were updated instead.

**Cost to change.** The label map and the index layout are `build_site.py` (with `IndexTests`); the README rules are `test_readme_layout.py`. A new tool page is one file in `docs/tools/` and one README row.
