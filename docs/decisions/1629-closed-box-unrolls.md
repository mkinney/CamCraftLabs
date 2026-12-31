---
issue: 1629
summary: "a part is called a bent sheet only when its skin does not close on itself: a shelled box whose walls run into each other and the floor is rated as a milled part"
---

## CamCraftLabs#1629 - a closed box is called a bent sheet part

**Decided.** MACH-SHEET-PART, the verdict "better made another way: cut and bent from sheet" and the sheet score cap no longer fire when the part's skin closes on itself: `other_ways::skin` (the unroll walk of CamCraftLabs#1296 and #1335, now public with its `Skin`) is `Closed` for a frame, a tube, or a box whose walls run into each other and the floor, and `analysis.rs` then rates the part as milled. A skin the walk does not reach (`Unclear`) keeps the advice: the finding says the part "looks like" a bent sheet, and the issue names only the two counter-evidences, a closed ring and bends that meet at a corner without a cut, and both show up as `Closed`.

**Why.** The report's open-top box, shelled with rounded upright corners, got "a 2.00 mm sheet with 8 bends" and the sheet verdict, though its four walls run into each other and into the floor and no flat piece can be bent to it. The walk already classed such a skin as `Closed`, but the sheet finding, the verdict and the cap ignored that.

**Dropped.** A new geometry check inside `sheet::detect`: detection stays about one thickness and bends, and the unroll question belongs to the walk that already answers it. Refusing every skin that is not proven flat (`Unclear` too): the hand-built test parts of CamCraftLabs#642 carry no edges between their flats and rounds, so the walk cannot complete on them, and a real part the walk cannot finish would lose advice it deserves. Gating only the verdict but not the finding: the two would disagree.

**Cost to change.** The match in `analysis.rs` is the one place to widen if a class of part later proves itself unrollable while the walk is unsure.
