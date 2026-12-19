---
issue: 31
summary: "Block-character before/after toolpath plots in the card (XY feed moves, braille cells, shared scale) and the `v` view"
---

## CamCraftLabs#31 - block-character toolpath plots in the card and the `v` view

**Decided.**
- `review-card` draws, for each changed, added or removed posted program, a before and an after plot of the XY feed path (`plots/<path>.before.txt` and `.after.txt` in the card directory). They are listed in `pictures.files` in pairs, and `pictures.status` becomes `text` (it stays `none` when no program changed). The card `schema` stays 1: the fields are the same, only their content is new.
- The plot is made from the program text with public RS-274 / ISO 6983 word rules: G0 to G3, G90/G91, X, Y, I, J, comments in parentheses and after `;`. Feed moves (G1, G2, G3) are drawn; rapids move the position and draw nothing. An arc with I/J is drawn from its centre in short chords; an arc with `R` is drawn as its chord. Z, tool and work offsets, and units are ignored.
- Drawing uses Unicode braille cells (2 x 4 dots), 48 x 16 cells. Before and after share one bounding box and one scale, so a moved path looks moved. A missing side is blank.
- The TUI `v` view reads those files and shows the pair side by side (it needs 101 columns: 2 x 48 + 3 + the border), scrolls with `j`/`k`, and says so when no program changed.

**Why.** The maintainer's second question is "is it right?", and a picture of the path answers it faster than a diff of numbers. Real images need CamCraft's own render, which needs a built `camcraft-cli` for both revisions; that is not available in CI. A plot made from the posted program works everywhere, in any terminal, is deterministic, and can be tested byte for byte. It is also what the issue names as the fallback.

**Dropped.**
- Plot of Z or of a side view: the first question for a 2D change is the XY path; a 3D case shows its change in XY as well in most cases. It can be added as a second plot pair.
- A plot from CamCraft's `.cl` golden files: that needs the `.cl` format of CamCraft; the NC program is what the machine runs, and the card is about that.
- Canned cycles (G73 to G76, G80 to G89), probing (G38.x) and non-modal axis blocks (G4, G10, G28, G30, G52, G53, G92) draw nothing. Cycles and probing still move the plot position (the next feed move starts from the last drill position); the non-modal blocks leave it where it was. Arcs are drawn only in G17; in G18/G19 they are a chord.
- Arc handling with `R`, offsets and a full interpreter: a plot that is wrong in a rare case misleads; the view states that it shows feed moves in XY only. An exact reading belongs to the rs274 read-back lane.
- Image protocols (kitty, WezTerm, iTerm2): they need real images, which this slice does not produce. Not done.
- A new crate for drawing: about 200 lines with no dependency.

**Cost to change.** Real images later add files to `pictures.files` with another `status`; the view picks the renderer by that status. A different plot size is the constant `plot::CELLS` (the view's width, `2 * CELLS.0 + 3` plus the border, follows from it).
- Dropped: Bridgeport row and frame forms (G184, G194) are still drawn as cuts when G1 is modal. This case is rare.
