---
issue: 1515
summary: "The fourth window test's point 2: the Wireframe line stands in the tab Fix step under the place, in both views, instead of only inside Why? five scroll steps down; the view inside the block stays the owner's verdict 2"
---

## CamCraftLabs#1515 - The Wireframe line stands in the step itself, not only inside **Why?**

**Decided.** The advice for faces the block hides (`status.selected.hint`, "Hidden behind others? Set
SolidCraft's Visual Style to Wireframe.") stands in every tab Fix step that has faces, right under
"Where:", with **Why?** shut as well as open (`steps::lines`). No new text: the key is already in every
catalog the status uses. The status stays the short "Blue on the part: the place of this step". The test
is `the_step_says_how_to_see_hidden_faces` in `crates/machinability-plugin/tests/steps.rs`, red without
the change. Row 2 of `docs/plugins-window-test-four.md` and verdict 2 follow the new behaviour; the row
asks for a new run at both sizes, which is the owner's or a job with a hidden screen's step.

**Why.** The fourth window test (2026-12-29, SolidCraft 0.76.0) still found point 2 "partly": the view
is inside the block with only a thin outline while the panel says "Blue on the part: the place of this
step", and the advice stands only in **Why?**, about five scroll steps down. The line now needs no
expansion and no scroll, which is what the row and the verdict ask about; the view itself is the
plugin's best already: it frames the step's faces (`view.fit`), and SolidCraft draws the block over
them.

**Dropped.**
- The line in the status, always in sight: dropped at the review of CamCraftLabs#1535, where its rows
  pushed the step out of sight at 1280 x 720; the decision stands, and the status stays short.
- The line only on the steps known to hide their faces (deep and narrow): the plugin cannot know whether
  the current view hides a face, and the conditional wording reads right on any step; the gate is the
  same "has faces" gate the status and the tab All use.
- A view of the plugin's own that shows the faces: whether the host applies a view command of its own
  after a plugin run is the host's doing (SolidCraft 0.60.2 `docs/plugins.md`, "View commands", applied
  only `view.fit` and `view.home`); the panel says how to see the faces instead, and verdict 2 decides
  the view.
- The same change in Moldability: its catalogs hold no Wireframe text, and the fourth window test found
  no buried advice there.

**Cost to change.** The line is one key reused from the status; a later move of it edits `steps::lines`
and the one test above together. If verdict 2 asks for a different place, the same two files change.
