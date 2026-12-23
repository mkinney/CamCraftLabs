---
issue: 1125
summary: "the required check `rust` is now the last job of ci.yml and is green only when every needed job is; a pull request that changes only text no crate reads starts no Rust test job, main runs every job; an older head's run is cancelled, never one of main; the crates that compute are optimized in the test builds with every check on"
---

## CamCraftLabs#1125 - CI: what a pull request must pass, and what it may skip

**Decided.** Four things that a merge depends on.

1. *The required check.* `rust` was the one Rust job. It is now the last job of `ci.yml`: it always runs, needs every other job and compares each result with the flags of the `changes` job (`scripts/workflows/gate.py`). A job may be skipped only when its flag is `false`. A failed, cancelled or unexpectedly skipped job, a missing flag, a failed `changes` job: red. The name stays because the branch protection of `main` asks for it. The build and tests are now the job `rust_tests`.
2. *Text only.* The Rust test jobs start on every change except one where each file is text that no crate reads (`scripts/workflows/scope.py`). The text folders are a list; a file in them still starts the jobs when its name occurs in the crates or their data, which is searched at each decision. A change of the glossary alone starts the one Rust test that reads it. No diff, an unknown path or an unknown event starts everything.
3. *Main runs everything.* A push to `main` starts every lane of `ci.yml`, also those that ran only on pull requests before. A run of `main` has a concurrency group of its own, so no run cancels it.
4. *Optimized test builds.* The crates that compute (`machinability`, `machinability-web`, `mold`, `nc-sim`, `ncfacts`) have `opt-level = 2` in the `dev` profile, which the tests use, and the dependencies have 1. Debug assertions and overflow checks stay on; a test refuses a profile that turns them off.

**Why.** GitHub counts a skipped required check as passed, and a job that has not started has no line in `gh pr checks`. With only a condition on the old `rust` job, a failed `changes` job would have made a pull request mergeable with no test run. Before this change the branch protection asked for the one Rust job, so a red plugin or page lane did not stop a merge by itself; now it does.

**Dropped.** A path filter on the whole workflow: the required check would then be missing on a text pull request, which blocks it for ever. A fixed list of the pages that tests read: it goes out of date without a sign. `opt-level = 2` for every crate: the others gain little and build longer.

**Cost to change.** A new job of `ci.yml` must be in the `needs:` of `rust`; `test_gate.py` says so. A job with a condition needs its flag in the lanes or in `gate.py`. Another name for the required check needs a change of the branch protection in the same minute.
