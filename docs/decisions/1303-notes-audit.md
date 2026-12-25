---
issue: 1303
summary: "the two wording findings of the audit of the 0.3.9 release: the notes say 1 mm where they said about 1 mm for the rim and the ring of the two examples, and the mold fragment of CamCraftLabs#1213 names the shallow-tray limit of CamCraftLabs#1203"
---

## CamCraftLabs#1303 - the 0.3.9 notes after the audit of the release

**Decided.** Two wordings, no check changes. The 0.3.9 section says the rim of the wheel example stands out 1 mm on each side, and the ring of the tray example is 1 mm high, where it said "about 1 mm"; the measured numbers of the two examples stay as they are (2.00 to 2.69 mm and 2.00 to 3.00 mm). The fragment of the mold crate for CamCraftLabs#1213 says the width of a low rim or a foot ring stays no wall by the fine-mesh step, and names the known limit of CamCraftLabs#1203: a shallow tray on a low ring looks like a wheel with an uneven rim, and can get the finding on a fine mesh.

**Why.** The last review of the release PR #1307 ([comment](https://github.com/mkinney/CamCraftLabs/pull/1307#issuecomment-8070400508)) measured both examples with the rim and the ring from 0.8 to 1.2 mm high, at 05533b9f, the commit v0.3.8 was built from, and at the release head: with 0.9 mm, 0.3.8 already gives the finding on both examples, so "about 1 mm" beside "0.3.8 gave no finding" is not exact; at 1.0 and 1.1 mm the text is right, so "1 mm" is exact. The fragment repeated the text of CamCraftLabs#1252 without its known limit: the published 0.3.9 notes already say the shallow trays on a low ring get the finding too, and the decision file of CamCraftLabs#1213 already names the limit, so only the fragment was loose.

**Dropped.** Changing the numbers of the two examples: the review's own parts gave 2.68 for the wheel at 1 mm, but the comparison parts of the release were not stored, the review says the text is right at 1.0 and 1.1 mm, and the notes keep the numbers of the comparison they were written from. Also dropped: touching the `check-part` entry of the 0.3.8 section, which the open PR #1265 (CamCraftLabs#1224) changes; when both merge, #1265's move of that entry stands, and this section keeps saying the entry was in the 0.3.8 download but not in its published notes.

**Cost to change.** Text only; the published v0.3.9 notes do not change with it. The fragment moves with the mold crate's fold-in.
