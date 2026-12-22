---
issue: 995
summary: "Refresh the support snapshot and matching reference run"
---

## CamCraftLabs#995 - Refresh the lists and reference programs together

**Decided.** Pin both lists to CamCraft main `8525821c4d174f8df89c23c160e1081c1d61c149`
(2026-12-22). Build camcraft-cli from that commit and regenerate LABS-TP1:
18 posts produce programs; 14 explicitly refuse this milling part. Commit the
manifest, setup sheet and programs only. Projects, build outputs and logs stay local.
No new dependency.

**Why.** The machine-first form already merged in CamCraftLabs#1006. The lists
still lacked four posts and three machines. The reference manifest and lists
must name the same commit. The three accepted Tormach reports retain their
original hashes and Silver evidence, with `older_post = true`; they no longer
rate the changed post. Add status and help rows for the four new posts.

The refreshed reference programs are not machine-cut evidence or a safety
certification. The previous snapshot and the owner's cut program remain in Git
history at Labs `2b16298df`. The reference still uses the original part parameters.
CamCraft refusals are recorded as refusals, not bypassed.

**Dropped.** Refreshing lists alone, relabelling historical measurements as
current evidence, or changing toolpaths to make a refused post succeed.

**Cost to change.** Run `support/refresh.py` on the chosen CamCraft commit,
build its CLI and run `support/testpart/make.py` with that binary and commit.
Review changed report hashes and status rows and rerun support/site tests.
A new current tier requires an accepted report against the new post hash.

Machine travels use each linear axis’s physical `stroke` when present, including
axes without a travel band. Only axes lacking `stroke` use `travel.max - travel.min`;
the band may describe work-origin limits rather than physical length. Both paths
convert inch values to mm. Historical reports and current tiers stay separate.
