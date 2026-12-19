---
issue: 222
summary: "the plugin's second release is `v0.2.0`, from what is on main (0.1.1 was never released); its notes are kept in `crates/machinability-plugin/CHANGELOG.md`"
---

## CamCraftLabs#222 - machinability plugin v0.2.0

**Decided.** The second release of the plugin is `v0.2.0`, built from what is on main; work that is still in open pull requests waits for a later release. The release notes are kept in `crates/machinability-plugin/CHANGELOG.md` and copied to the plugin repository's `CHANGELOG.md` by `publish.py --notes`. Publishing stable releases is pre-approved ([comment](https://github.com/mkinney/CamCraftLabs/issues/222#issuecomment-7582791825)).

**Why.** Since `v0.1.0` the plugin gained checks, fixes, settings and permissions, which is more than a patch release. The 0.1.1 that main carried (CamCraftLabs#310) was never released.

**Dropped.** Releasing it as `v0.1.1`. A section in `release/solidcraft-machinability/repo/CHANGELOG.md`: that template has no release sections, and a test holds it so.

**Cost to change.** Before the tag is pushed, an edit of the version and the notes. After it, a pushed tag is never moved, so a change is the next version.
