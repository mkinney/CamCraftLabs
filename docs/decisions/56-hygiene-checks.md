---
issue: 56
summary: "Hygiene checks: one script per tool over a shared-object clone, shared findings form, semver against a fixed release type, polite cached lychee, proposed configs from a triaged baseline"
---

## CamCraftLabs#56 - hygiene checks for CamCraft: links, spelling, dependency licences and advisories, semver

**Decided.** Five checks, one POSIX shell script each (`hygiene/check-*.sh`), with `run-all.sh` to run them on one ref and `to_findings.py` (stdlib Python) to turn the tools' raw output into the shared findings form of CamCraftLabs#34. The tools are called as external programs: lychee, typos-cli, cargo-deny, cargo-audit and cargo-semver-checks. The scripts read CamCraft through a shared-object clone of one ref (`export-tree.sh`), with `testdata/` left out of the checkout. The proposed configs live in `hygiene/config/`, and the baseline report is `docs/hygiene-baseline.md`.

**Why.**
- *Shared-object clone.* It never touches the HEAD, index or working tree of the CamCraft clone, and it keeps the history that cargo-semver-checks needs for `--baseline-rev`.
- *Fixed semver release type.* cargo-semver-checks normally takes the release type from the version numbers. CamCraft's 0.29 to 0.30 counts as a major change, so the baseline run skipped all 279 lints and passed everything. `HY_SEMVER_RELEASE` (default `minor`) now says which release type to check against.
- *Advisories in cargo-audit only.* cargo-deny runs only licences, bans and sources, so the advisory database is read once.
- *One finding per item.* cargo-semver-checks lists an item once for each path that reaches it, and cargo-deny reports an unlicensed crate both as an error and as a warning. Each now gives one finding.
- *Local paths removed.* `lib.sh` removes the path of the tree (logical and physical), of the output directory and of the home directory from every tool output, so reports hold only repository paths.
- *Polite lychee.* lychee keeps its cache outside the throwaway tree, so a second run within 7 days does not ask a cached URL again. The bare run is always offline. Each host gets one request at a time, at most one per second, with no retries.
- *Site links.* lychee leaves local links of Zola pages (`@/`, static paths) and Tera templates to a check of the built site, because they cannot be resolved from the sources. In the baseline they were 449 of the 456 local errors.

**Dropped.**
- *A Rust binary for the parser.* The scripts are glue around external tools. Python's stdlib is enough, and CI already has it. The Rust `findings` crate still validates the golden report (`crates/findings/tests/hygiene_report.rs`).
- *Running the checks in CI here.* They need a CamCraft clone and, for lychee, the network. CI runs the seeded-case tests and a shell syntax check.
- *Advisories in cargo-deny as well.* It would only duplicate cargo-audit.
- *A second network run of lychee to measure the proposed config.* The remote numbers come from filtering the one run, so no URL was asked again.
- *Excluding `RECOMMENDED.md` or `docs/research` from typos.* That would hide the real findings in them. Lines quoted on purpose can be marked `typos:ignore-line` instead.

**Cost to change.** Each check is about 20 lines of shell and one parser function. A new tool adds both, plus a seeded raw file and a golden update. The entries marked "owner decides" in `deny.toml` and `audit-ignore` are CamCraft policy: at fold-in, CamCraft's maintainer keeps or drops each one, and the scripts do not change.
