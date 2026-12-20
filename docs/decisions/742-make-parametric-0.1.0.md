---
issue: 742
summary: "Make Parametric 0.1.0: the changelog fragments go into the 0.1.0 section, dated the day of this PR as the other plugins' version changes are; the README names the limits of CamCraftLabs#780 and #800 and SolidCraft's parameter behaviour of #803; the 23 translations on main ship in it, but 0.1.0 shows English only"
---

## CamCraftLabs#742 - Make Parametric 0.1.0, before its first release

**Decided.** The six fragments in `crates/make-parametric-plugin/changelog.d/` move into the
`[0.1.0]` section, which is dated 2026-12-19, the day of this PR. The other plugins date a version
on the day of its version change (CamCraftLabs#708); `publish.py` dates the public repository's
section on the day it runs. The section is written for a first release: no "Fixed" lines for faults
that no published version had. It names the known SolidCraft behaviour of CamCraftLabs#803 as a
limit. The public README gets the limits that merged since it was written: 120 parameters per
Apply, the input and feature caps, the 1 MiB parameter list, 105 sketches and extrudes together per
scan, the 64 KiB record of ticks and names (kept for the open design only), the names `e`/`E`, and
#803. The README and the changelog say that the plugin has 23 translations, that no native speaker
has reviewed them, and that 0.1.0 always shows English.

**Why.** `changelog.py --release` refuses a version that already has a section, and the `[0.1.0]`
section was written by hand before the fragments rule, so the move is by hand, with the same
result. The release is cut from a `main` commit, so `main` must be green at that commit.

**Dropped.** A release before the later translations: CamCraftLabs#793 and #809 are on `main` now
and merged into this branch, so all 23 translations (the first six are CamCraftLabs#784) ship in
0.1.0, and this PR changes no catalog. New pictures of the panel: they need SolidCraft's window
(docs/make-parametric-plugin.md, "Pictures").

**Cost to change.** Another date or wording is an edit of the section before the release; after
it, the section is public and stays.
