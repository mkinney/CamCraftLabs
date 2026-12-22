---
issue: 959
summary: "Moldability and MoldCraft 0.7.0 run together on four sample parts: the results, the undercut and draft comparison, the plugin-to-plugin answer from SolidCraft 0.68.0's docs, and the README recommendation"
---

## CamCraftLabs#959 - Moldability and MoldCraft together

**Decided.** The two plugins are proved to work one after the other on four of our own synthetic
parts (clean, low draft, side undercut, thin wall), headless with `solidcraft-cli` 0.68.0:
Moldability 0.3.3 and MoldCraft 0.7.0 (released zips, digests in the page), both installed the way
Install does, at the same pull (+Z) and parting height (the part's base). The results, the
comparison and the mapping are in [docs/moldability-moldcraft.md](../moldability-moldcraft.md). A
SolidCraft plugin can start another plugin's command (`commands.run` reaches `plugin.run` with the
`plugin` group granted); neither released plugin asks for that group today. The page recommends that
our README point to MoldCraft for slides and curved partings; the README edit itself is left to the
owner, because it is a public recommendation of a third-party plugin and the issue keeps any contact
with its author the owner's.

**Why.** The issue asked whether the two work well one after the other, with the results checked
against the parts' known dimensions. They agree on every geometric fact we could test: the window is
an undercut a Z-only mold cannot release (Moldability: MOLD-UNDERCUT, will_fail; MoldCraft: builds a
slide leaving +Y at the window, or reports it left with side actions off), the square walls have no
draft (both flag them), the clean part is ready (both). The one real difference is the draft limit
after Fix draft: our fix tapers faces to exactly the limits our cited rules give (0.5 deg outside,
1.0 deg inside, measured 0.5000/1.0000), and our re-check passes; MoldCraft's single 1 deg default
threshold still counts the 0.5 deg faces, and its 0.05 mm triangle sampling scatters the faces that
sit exactly on a threshold. Neither measurement is wrong; the thresholds differ, and MoldCraft's
`draft_angle` is a field the user sets. No result on our side was wrong, so the issue files no new
issue. The plugin-to-plugin answer is cited from SolidCraft v0.68.0 (`docs/plugin-runtime.md`
"Command and data surface", `docs/plugins.md`, `crates/engine/src/plugin.rs`,
`crates/craft-plugin/wit/plugin.wit`), the version the pinned CLI comes from.

**Dropped.** Running MoldCraft through the desktop app: a background job has no screen, and the
headless CLI runs both plugins the same way. A live cross-plugin call (a demo plugin whose manifest
asks for the `plugin` group and runs `solidcraft-mold.injection-mold`): it would need a new manifest
permission and an approval no user has given, and the issue asks whether it can be done and which
values map, cited from SolidCraft's documentation or code — which the page does. Mapping MoldCraft's
non-axis pulls, fan/tab/tunnel/pin gates and texture to Moldability values: no fields exist for
them, and the page says so instead of forcing a mapping. Changing Make mold or the plugin manifests
in this issue: the issue forbids it (no change to Make mold), and adding the `plugin` group to
Moldability is a permission change for the owner to decide.

**Review fixes.** The review at 9c8c2401 found four things on the page, now fixed: the approving
installs carry `--keep-plugin-approvals` (SolidCraft v0.68.0 docs/plugins.md, Headless use: an
approval otherwise lasts for its run only) and the recipe says where the two approval hashes come
from (each reviewed dry run answers them); the recipe now runs Fix draft, saves and re-checks the
fixed design and builds MoldCraft from it; the parting mapping gives the conversion to height
above the base (the check's parting minus the part's lowest point along the pull) and says the
other signs and directions are untested; and the window's faces are described as the fixture makes
them (two vertical, parallel to the pull; two across it). The page tests are
`crates/moldability-plugin/ci/test_moldcraft_page.py`. The review at ae8c48ae found two more, now fixed: the recipe makes the work folder (`mkdir -p "$WORK"`) before the approving install, which refuses a folder that does not exist — the whole recipe was rerun end to end in a fresh directory with both release zips; and the gate mapping says the gate side must be perpendicular to the pull, since `gate_side` ±Z is refused at a Z pull (ran every listed value: ±Z refused, ±X, ±Y and auto accepted).

**Cost to change.** The page records versions and digests, so a later run re-pins them in one table.
If MoldCraft or SolidCraft changes the draft-check accounting or the plugin groups, the comparison
section and the citations need a re-run at the new versions; the harness commands are in the page.
If the owner decides on the README line, it is one sentence in
`release/solidcraft-moldability/repo/README.md` after the Make mold paragraph, and the next release
publishes it.
