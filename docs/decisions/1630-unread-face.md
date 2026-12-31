---
issue: 1630
summary: "Machinability checks the other faces of a part with a face that its STEP reader cannot read: MACH-FACE-UNREAD names the face by its number in the file, no number that needs the whole part is given (`score` and `setups` are null, `reply_format` 2), a damaged boundary refuses the file, and all that changes, plans or molds a part still refuses it"
---

<!-- provenance: decision record for CamCraftLabs#1630; our own text. -->
## CamCraftLabs#1630 - One face that cannot be read

**Decided.**

- *The other faces are checked.* The machinability page and the plugin's rating read a part with `step::read_to_rate`. A
  face whose surface cannot be read gets a flat stand-in over its boundary, and MACH-FACE-UNREAD (a note, no points)
  names it by its number in the file.
- *When in doubt, refuse.* The file is an error that names the face, as before, when a boundary lost a part of itself, when
  an edge does not lie on a face that was read or has not two faces, or when a face is missing beside the unread one
  (then the numbers are not those of the file). Only a face that is alone in its shell can be a whole ball or ring.
- *No number of the whole part.* Score, size, volume, setups, clamping, stock, tools and other ways to make the part are
  left out, and the answer says why in their place. The verdict is "not fully checked", or "impossible" when a
  finding on the good faces says so.
- *No stand-in in a finding.* The checks run without the face, and with its stand-in moved in and out; where the face
  can be the rest of a hole, also with the whole hole. A finding that is not the same each time is left out.
- *It cannot pass as good.* The plugin never answers "Ready to make" for such a part. A requirement fails on a finding on
  the good faces, and is else "Needs review". A part with no face that can be read is still an error.
- *What acts on the part refuses it.* The fixes, the jaws, the page Make it and Moldability read with the strict
  `step::read`, or ask for every face first, and name the face in the refusal. A mold is made from every face.
- *The data format.* `Face.kind` of the B-rep facts has one more word, `unread`; only `read_to_rate` writes it. The
  analysis JSON and the reply of `rate` have `unread`, the numbers of these faces. For such a part `score` and `setups`
  (and `bbox_size` and `volume` in the analysis) are `null`, and the reply has `reply_format` 2: a changed type raises
  it (docs/decisions/395-agent-commands.md). The reply of every other part keeps format 1.

**Why.** A rating is advice about many faces, and one bad face took all of it away. But a size, a bar or a score that
holds a stand-in is wrong and does not look wrong. A tool path, a jaw or a mold is made from the faces, so there a missing
one is a wrong part.

**Dropped.** A score "without that face": it reads as the score of the part. A size of the good faces alone: a ball on a
post is then as thin as the post. To take points for the face: it is no fault of the part. Stand-ins in Moldability: draft
and parting need the true face.

**Not decided here.** A face that the STEP library leaves out, with no other fault in the file, still goes without a word, as
before: CamCraftLabs#1656.

**Cost to change.** The reader's part is `crates/machinability-web/src/shell_audit.rs` and `stand_in.rs`, and what the
analysis does with it is `crates/machinability/src/unread.rs`. A rating of such a part takes three or four runs of the checks.
