Run: `schema-fingerprint replay --checkout <camcraft> --ref upstream/main --count 20 --format json --allow-findings`

CamCraft ref: `upstream/main` at `035655762553618885191d6ab76f0dc2be6085ad`, recorded 2026-12-08. The replay covers the last 20 first-parent merge commits that touch files under `crates/app/src/project`; each row compares the merge base with the merged head.

Summary: **14 rows changed a saved shape; 8 had no version bump; 11 had no changed migration fixture; 33 shared-form findings.**

In plain words: of the last 20 merged pull requests that touch any `.rs` file
under the saved-type root, 14 of the 20 changed a saved type; the other 6
touched the root without changing a shape and are kept as visible rows.

| PR | Merge | Base | Head | Shape changed | Changed types | Version changed | Fixture changed | Missing bump | Missing fixture |
|---:|---|---|---|---|---:|---|---|---|---|
| #6093 | `03565576` | `a6270d8a` | `6ed52206` | yes | 1 | no | yes | yes | no |
| #6121 | `b7a8a75a` | `10481734` | `733f15b5` | yes | 3 | no | no | yes | yes |
| #6216 | `8502d85d` | `de7fdfae` | `7891404b` | no | 0 | no | no | no | no |
| #5688 | `60a3785c` | `961e1597` | `4459f79c` | yes | 3 | no | yes | yes | no |
| #5834 | `53f80858` | `03fd03e5` | `921e6ad8` | yes | 1 | yes | no | no | yes |
| #5847 | `06133ac1` | `0f58769f` | `5343ba5d` | no | 0 | no | no | no | no |
| #5477 | `163fcb33` | `66f3904e` | `059d0bc3` | yes | 1 | yes | no | no | yes |
| #5526 | `6fd91490` | `5077a223` | `329dd1c1` | yes | 2 | no | no | yes | yes |
| #5217 | `a35ea770` | `ce5a5e8c` | `996d5b65` | yes | 1 | yes | no | no | yes |
| #5068 | `50fd1580` | `baf2c6ed` | `c74aef1a` | yes | 5 | no | no | yes | yes |
| #5333 | `1d727908` | `48ea7c12` | `8d7830f3` | yes | 1 | no | no | yes | yes |
| #5518 | `296f4a40` | `ecf70ea9` | `e001d246` | yes | 2 | no | no | yes | yes |
| #5265 | `ae19b8cd` | `2f9d92c3` | `06182046` | no | 0 | no | no | no | no |
| #5423 | `5633877d` | `9e0b0b72` | `33ed9507` | no | 0 | no | no | no | no |
| #4654 | `46101c2b` | `889027f5` | `3e5d8bfb` | yes | 3 | yes | no | no | yes |
| #5076 | `851b0a5f` | `ff65fe63` | `a6854e82` | no | 0 | no | no | no | no |
| #5079 | `75de81c8` | `ba1d45f0` | `71da8d62` | yes | 5 | no | no | yes | yes |
| #5044 | `ca7601ad` | `0dadb04e` | `fd886ceb` | yes | 2 | yes | yes | no | no |
| #5213 | `0dadb04e` | `24b84657` | `54ad5ed9` | no | 0 | no | no | no | no |
| #5007 | `f4b40213` | `8fa14269` | `200c9229` | yes | 1 | yes | no | no | yes |


The 8 missing-bump rows are findings for the CamCraft owner, not automatic defects: CamCraft has a recorded law of some additive keys that need no version step. The tool makes each such change visible with its shape hash, version constants and fixture status. No finding was posted on a CamCraft pull request.

One finding in the shared Markdown form:

```markdown
- **costly** `SCHEMA-FP-SHAPE-NO-VERSION` Saved type ParamsDto changed shape without a version bump
  - where: `crates/app/src/project/params.rs`, changed: 22fbeab0be3d -> 23513f64928c
  - why: A saved type is the contract between a file and a later build. An old reader can accept a new file and drop a key, or refuse it with a confusing error, because its version check still passes.
  - measured ParamsDto shape hash 23513f64928cb29de244b15cf33e2404de5939f50ee9d64f65fbbb717db0f19f, limit version must change; it stayed COARSE_CAUSE_PROJECT_VERSION=95, CONTOUR_FINISH_PROJECT_VERSION=90, MODEL_GROUP_PROJECT_VERSION=91, PART_IN_SPINDLE_PROJECT_VERSION=86, PREDRILLED_ONLY_PROJECT_VERSION=94, PROJECT_VERSION=88, RETRACT_FEED_PROJECT_VERSION=93, TIP_FORM_PROJECT_VERSION=79, TRUNNION_MOUNT_PROJECT_VERSION=89
  - source: CamCraftLabs#116
  - suggestion: Bump the project version and carry old files through an explicit load migration. (trade-off: Older builds then refuse the new file; the migration code and its test grow.)
  - suggestion: Keep the version only if the change is provably inert, and record that proof with a migration fixture. _(not sure)_ (trade-off: This relies on the default being exactly the old behaviour; a missed key can still load wrong.)
```
