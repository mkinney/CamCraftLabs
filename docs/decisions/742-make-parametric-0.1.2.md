---
issue: 742
summary: "Make Parametric 0.1.2: a version bump only, so the release copies the Workshop page of #848 (docs/workshop.md, captioned pictures) into the release repository; no code change"
---

## CamCraftLabs#742 - Make Parametric 0.1.2

**Decided.** Bump the plugin to 0.1.2 with a changelog entry and no code change. The Workshop reads the release repository, and `publish.py` writes that repository only for a version newer than the last release, so the Workshop page from #848 reaches the listing only with a new version.

**Why.** The owner asked for better Workshop listings (2026-12-20). Make Parametric releases are pre-approved.

**Dropped.** Waiting to ship the page with new pictures: the new shots come later, in their own release.
