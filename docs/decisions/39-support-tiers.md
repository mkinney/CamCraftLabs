---
issue: 39
summary: "Support-tiers prototype: Python rules as tests, generated post list with the CamCraft commit, software checks apart from the tier, form plus intake script, local static page"
---

## CamCraftLabs#39 - support-tiers prototype

Prototype of NeoTech/Camcraft#5157 (design) and #5162 (data file, rules, page). Usage and files: [`docs/support-tiers.md`](../support-tiers.md). Item 6 (real reports) is not part of this PR.

### Rules and tools are Python with the standard library; Rust is not used

**Decided.** The rule tests, the page build, the list generator and the intake script are Python 3.11+ (standard library: `tomllib`, `unittest`, `hashlib`, `html`). CI runs them as a new job `support` in `ci.yml`. No dependency is added.

**Why.** The repository already has Python scripts for the pilot (`pilot/run-pilot.py`). The work is data files, a table and string handling. A Rust version would need a TOML crate and an HTML or template crate (new dependencies that CamCraft's maintainer decides one by one), and CamCraft's own site test will be written in its own way at fold-in. What moves across is the data file and the rules, which are stated in the docs and the tests.

**Dropped.** A Rust crate with `toml` and `serde` (dependencies for a prototype). A static-site generator such as Zola (CamCraft's site tool; heavier than one page, and it would tie the prototype to CamCraft's site layout before the maintainer decides).

**Cost to change.** Low. Four small scripts and two test files; the data files do not depend on the language.

### The list of posts is generated and stored with the CamCraft commit

**Decided.** `data/support/posts.toml` is written by `support/gen_posts.py` from `BUILTINS` in `crates/app/src/posting_files.rs` of CamCraft `upstream/main` (commit `49a77a95ad9a0b6d1fe9a151646695b197915984`, 28 posts), read with `git show` and `git ls-tree` only. It stores each post's name, `.cps` file, SHA-256 and golden count, and the commit. The generator resolves the one entry that is a constant (`super::agie::POST`) by reading that constant. An optional test (`CAMCRAFT_CHECKOUT`) checks that the file equals the generator's output for the stored commit.

**Why.** #5162 wants the page to list every name in `BUILTINS`, and the hash of the `.cps`. The hash is of the file bytes at the commit, so a changed post shows as a changed hash when the list is regenerated. The row rule then fails the test, as #5162 asks, and the test never writes a hash.

**Dropped.** Reading the list at CI time from CamCraft `main` (CI would turn red whenever CamCraft changes any post, with no change in Labs). A nightly drift workflow (a follow-up if the maintainer adopts the idea). A hand-written list (the error that #5161 reports).

**Cost to change.** Low. Re-run the generator.

### Software checks: only recorded results; the rest is "not checked"

**Decided.** `data/support/software-checks.toml` holds only results that Labs has: the nc-lint lane result (`docs/nclint-lane.md`, CamCraft `2c189627b`: Fanuc 42 programs and Haas 22 programs, 0 findings) and the rs274 read-back of the pilot (`pilot/results/readback.txt`: Fanuc, Haas, Tormach PathPilot, LinuxCNC). A post or column that is not listed is "not checked". The GRBL read-back (CamCraftLabs#26) has no result, so the Grbl posts are "not checked". The golden count (programs in the post's own directory in CamCraft) is shown as coverage. The read-back numbers were counted from `readback.txt`, and each detail line names its source. The Fanuc golden count in its own directory is only 6: the default Fanuc post's other goldens sit at the top level and in the catalog, and the lint detail names them.

**Why.** The issue asks for "the results that Labs already has", and unknown is "not checked". A column that guessed would look like a claim about the post. The column is marked "software check, not a cut", and a test shows that the checks change no tier.

**Dropped.** Running the lane or the read-back for each post to fill the column (new work, and the lane has no rule set for most posts). A "pass" for a post with a golden only (a golden test is not a check of the control).

**Cost to change.** Low. A new result is a new table in the file; the page and the tests read it as it is.

### Row rules: the choices where #5162 is silent

**Decided.** (1) The row has exactly the fields of #5162 (eleven keys: its "control and NC software" is stored as two). One more key, `older_post = true`, is the person's mark that #5162 requires ("marks each current row ... as an older post"). (2) The two rules "Platinum, Gold and Native need `measured-part`" and "an air cut or a simulator supports Silver at most" name the same set of rows, so one check enforces both. (3) "Two current rows disagree" is judged for one post and one feature, across machines, following #5157 (one tier for a post and a feature; the worse tier and both rows). Pending rows set no tier. (4) The Native note is the phrase "maintainers cut a measured part" (any case) in `notes`. (5) A row marked `older_post` whose hash equals the current post file fails (`older-mismatch`): the mark would hide a current row. (6) `tester` and `notes` must not hold an e-mail address (a test; the form also says it).

**Why.** Each is the smallest reading of #5162 that a test can check. Item (6) is the issue's "no e-mail or address is stored", as far as a pattern can enforce it.

**Dropped.** A per-machine tier (the issue and #5157 give one tier for a post and a feature). A stored `status` field with more values (one boolean is enough). A free-text Native note (a test cannot check it).

**Cost to change.** Low to medium. A different rule is a change in `check_rows` and its test; a field change touches the form, the intake script and the data.

### Intake: a form, a script that prepares a row, a person who accepts

**Decided.** `.github/ISSUE_TEMPLATE/support-report.yml` has one field for each row field, plus a safety notice and a confirm box. Its post, feature, tier and evidence lists equal the data files (a test). The form lists no Native and no Pending. `support/intake.py` reads the issue body, prints the row, and with `--write` appends it to `support.toml` only after every rule passes. A report for an older post file needs `--older-post`. The script does not call GitHub and opens no PR. A person runs it and opens the PR, and a second person reviews that PR.

**Why.** #5157 says that a maintainer accepts a row only in a pull request, and that an open issue changes nothing. A bot that opens PRs would make the acceptance automatic. The script keeps the steps that can go wrong (field names, hashes, escaping) out of hand work.

**Dropped.** A GitHub Action that turns a labelled issue into a PR (needs write permissions and acts without a person). A Discord path (#5157 leaves it to the maintainers). Asking the reporter for no hash and filling it in from the list (a report on an older post file would then look current).

**Cost to change.** Low.

### The page: one static HTML file, built locally, not published

**Decided.** `support/build_page.py` writes `site-out/support/index.html` (ignored by git): the statements "a tier is not a safety certificate" and "a software check is not a cut", the number of reports per tier, a table by post with the tier of each feature, the reports (older ones struck through and marked), the software-checks column, and a filter by feature and tier in a few lines of inline script. The page has a content-security policy, no external request, no cookie and no tracking. CI builds it to prove that it builds, and stores no artifact. The build fails if a shipped post is missing from the page.

**Why.** The issue says static, local, no tracking, not published: publishing on the owner's site needs the owner's OK, and the CamCraft maintainer's OK, because the page names CamCraft posts. A CI artifact is visible to anyone who can see the run, so none is stored.

**Dropped.** Publishing on GitHub Pages or the owner's site (needs the OKs above). A JavaScript framework. A filter that works without JavaScript (the page itself reads without it).

**Cost to change.** Low. At fold-in the page is rewritten for CamCraft's Zola site; the data and the rules are what moves.

### Item 6 stays open

**Decided.** The data file has no report rows. The PR says "Refs #39", not "Fixes". The first measured-part report comes from the owner of a real machine, through the form.

**Why.** A row without a measured part from a machine owner would be invented evidence.

**Cost to change.** None.

**Later.** Item 6 was done by CamCraftLabs#110: the first two real measured-part reports (CamCraftLabs#107, CamCraftLabs#109) came through the form and became rows. See [107-first-support-reports.md](107-first-support-reports.md).
