---
issue: 1116
summary: "A STEP replay pair can name trial edits (one dimension changed, what must stay fixed) and can expect a tree that is wrong on purpose; unknown keys in a pair are refused"
---

## CamCraftLabs#1116 - Trial edits and wrong-on-purpose trees in the STEP replay check

**Decided.** An entry of a pairs file takes two optional keys. `edits` lists trial edits: one
`timeline.edit` of one field or one `parameters.change`, what it `holds` and what it `gives`. `expect`
says that a tree is wrong on purpose: `wrong_shape` must have the sizes of the STEP (volume, area, face
count, box) and fail the comparison; `wrong_on_edit` must pass the comparison and fail a trial edit. An
entry with any other key is refused. An entry with only `step` and `script` is checked as before.

**Why.** The pairs file is a format that others write (tangency-labs/solidcraft#11151). A tree can rebuild
the STEP exactly and still be wrong as a parametric model: in `replay/plate-width-drifts.json` the plate
becomes 42 mm long instead of 40 when its corner radius goes from 3 to 5 mm. The comparison alone passes
it. An unknown key is refused because a misspelt `edits` would skip the edits and pass. An error while
running a tree, or a held cylinder that is not in the part, never counts as "wrong tree found".

**Dropped.** Changing the number in the script text and replaying it: a pick such as an edge point is a
coordinate in the script, so it could miss after the change, and a user edits the feature and not the
script. Comparing the edited part with a second STEP: it needs one more file per edit and does not say
what moved.

**Cost to change.** A new kind of thing to hold (a cone, a plane) needs a reader in `ci/trial_edit.py` and
a test. A renamed key breaks the pairs files of others.
