---
issue: 742
summary: "Make Parametric 0.1.0: the changelog fragments go into the 0.1.0 section, dated the day of this PR as the other plugins' version changes are; the README names the limits of CamCraftLabs#780 and #800 and SolidCraft's parameter behaviour of #803; the six translations get error.too_large so main is green before the release"
---

## CamCraftLabs#742 - Make Parametric 0.1.0, before its first release

**Decided.** The four fragments in `crates/make-parametric-plugin/changelog.d/` move into the
`[0.1.0]` section, which is dated 2026-12-19, the day of this PR. The other plugins date a version
on the day of its version change (CamCraftLabs#708); `publish.py` dates the public repository's
section on the day it runs. The section is written for a first release: no "Fixed" lines for faults
that no published version had. It names the known SolidCraft behaviour of CamCraftLabs#803 as a
limit. The public README gets the limits that merged since it was written: 120 parameters per
Apply, the input and feature caps, the 1 MiB parameter list, 105 sketches per scan, ticks and names
kept for the open design only, the names `e`/`E`, and #803. The six translations on `main` get the
`error.too_large` text of CamCraftLabs#809 (the same lines), because `tests/translations.rs` has
failed on `main` since CamCraftLabs#800 merged before them.

**Why.** `changelog.py --release` refuses a version that already has a section, and the `[0.1.0]`
section was written by hand before the fragments rule, so the move is by hand, with the same
result. The release is cut from a `main` commit, so `main` must be green at that commit.

**Dropped.** Waiting for CamCraftLabs#793 and #809 (seventeen more languages and Hindi) before the
release: they are a separate review, and their lines for the six catalogs are the same as here,
so they merge after this without a conflict in those lines. New pictures of the panel: they need
SolidCraft's window (docs/make-parametric-plugin.md, "Pictures").

**Cost to change.** Another date or wording is an edit of the section before the release; after
it, the section is public and stays.
