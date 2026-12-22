---
issue: 558
summary: "the release writes `solidcraft-workshop.json` for each plugin from the package's `plugin.json` and checks it against the Workshop's rules (in the allowed files, so a release no longer deletes it); machinability ships a 1200 x 900 cover cropped from its panel screenshot, moldability none until it has a screenshot"
---

## CamCraftLabs#558 - The release writes `solidcraft-workshop.json`

**Decided.** `publish.py` writes `solidcraft-workshop.json` into each plugin repository for every release, from the `plugin.json` inside the release zip (`release/solidcraft-machinability/workshop.py`). The file is in the allowed-file set (`CORE`), so a repository without it is refused, and `only_allowed` checks it against the Workshop's published rules before anything is committed: no unknown key, tags format, summary length, version equal to the tag, known permissions and never a network one, one `package`, every listed `path` present, the cover a 1200 x 900 PNG. Permissions are mapped from `runtime.permissions`; a permission with no Workshop name is refused until its mapping is added. `summary`, `category` and `tags` are per plugin in `META`, copied from the owner's hand-added files (4a66fe4, 3ea625e). The package is listed as an `asset`, the cover as a `path` at the tag. Machinability ships `docs/cover.png`, cropped from its existing README screenshot of the panel on the demo part (no top bar, so no SolidCraft logo; no private part). Moldability lists no cover yet: it has no screenshot, and SolidCraft may not be opened from a background job. Nothing was pushed to either release repository and no release was published.

**Why.** The release replaces the repository's files with the reviewed ones and removes every other file, so the hand-added file would go with the next release and the Workshop would stop updating. Generating it from the package keeps `version`, `min_app_version` and the permissions equal to what the zip declares, so they cannot drift from the tag.

**Dropped.** Keeping the file in `KEPT` (as `CHANGELOG.md` is): its `version` would need a hand edit for each release and could differ from the tag. A static copy in the template: the same drift. Listing a made-up cover for moldability: it would not be a SolidCraft screenshot of the plugin.

**Cost to change.** A new Workshop rule is a change in `workshop.py` and its tests. The Workshop's spec is read from tangency-labs/workshop-docs (`docs/manifest.md`); if the site's guide changes, `check` must follow it.
