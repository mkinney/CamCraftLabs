---
issue: 613
summary: "MOLD-HOLE-EDGE: the web is measured from the side of the hole (1 x D, 3 x D threaded, the larger D of a pair), to side faces that lean up to about 10 degrees; costly only in a glass-filled plastic, from a new `glass_filled` field of the material rows or the `glass_filled` setting; threaded holes are named by face id; a book rule may have `source_checked: false` while it names an open question"
---

## CamCraftLabs#613 - moldability: the web beside a hole (MOLD-HOLE-EDGE)

**Decided.**

1. **The web is measured from the side of the hole.** It goes from the hole wall to a flat side face, or to the wall of the next parallel hole. The limit is 1 x the hole diameter, and 3 x for a threaded hole (`web_ratio` and `thread_ratio` in `data/mold/rules.json`). Two holes are judged by the larger diameter, and by 3 x when either is threaded. A ray must confirm that material, not a notch, lies between.
2. **A side face may lean up to about 10 degrees from the hole axis.** A wall with draft counts, and the thinnest web over the depth of the hole is the one that is judged. The web goes to the nearest point of the face in any direction around the axis, not only along the face's normal; a ray to that point must meet the face first.
3. **Costly in a glass-filled plastic, a note in an unfilled one.** The plastic is filled when its row in `data/mold/materials.json` has `glass_filled: true` (`pa66-gf`, `pa6-gf`) or when the setting `glass_filled` is true. The setting can only add: `false` does not turn a filled grade into an unfilled one.
4. **The user names threaded holes by face id.** This is the setting `threaded_faces`. An id that is not the wall of a hole is an error, not ignored.
5. **The new fields are optional.** `glass_filled` (default false) and `threaded_faces` (default empty) are new in `Settings` and in the MCP tool `check_part`; the command line has `--glass-filled` and `--threaded`. `glass_filled` is also a new optional field of a material row. Settings and rows without them read as before. The rule is for injection only: a casting check does not read the two settings.
6. **A book rule may be unchecked while it names an open question.** `check_sources` refused each book rule with `source_checked: false`. It now accepts one that names an open question with `needs` = `source` (`pages_open`). MOLD-HOLE-EDGE and CAST-JUNCTION are such rules. MOLD-HOLE-EDGE names `OPEN-HOLE-EDGE-PAGE`, and each finding shows "(page not yet checked)". An unchecked book rule with no such open question still fails.

**Why.**

1. The source (DARCOM-P 706-314, p. 6-5, as CamCraftLabs#613 gives it) does not say if the distance is from the centre or from the side. From the side is the stricter reading. The larger diameter and the larger ratio are the strict choices for a pair.
2. The same tool asks for draft on side walls. With the first limit (about 1 degree) a plate with 2 degrees of draft and a web of half a diameter gave no finding (test part `hole_edge_draft`). Ten degrees is our own choice: it takes in normal draft and leaves out a 45 degree chamfer.
3. The source covers glass-filled resins only, so the costly grade is limited to them. A field in the row is explicit; a guess from the id or from the `bend` note could be wrong for the next grade. The setting stays for a filled grade that is not in the table.
4. A STEP file does not say that a hole is threaded. A wrong id that is ignored would judge a threaded hole at 1 x D without a word.
5. The author of the rule did not read the page. To mark it as checked would claim a reading that did not happen; the open question keeps the gap visible in the data and in the output.

**Known limits.** A hole with draft (a cone) and a curved side face are not measured. The web between two holes is measured along the line of their centres only; a notch on that line hides the pair, and the thin webs to the notch's own flat faces are reported for each hole instead. A side face whose nearest points are all hidden behind a curved face is not reported. The plugin dialog and the browser page have no input for the two settings: there the grade comes from the material, and each hole is judged at 1 x D. The findings are design advice; no G-code depends on them.

**Dropped.**

- The web from the centre of the hole: less strict, and the source does not ask for it.
- Costly for every plastic: the source does not support it.
- `source_checked: true` on the word of the issue, and holding the rule back until the page is read.
- Finding threads from the hole size: a tap-drill size is also a normal hole size.

**Cost to change.**

- The source, once someone reads the page: set `source_checked` to `true`, correct the page or the ratios if needed, remove `OPEN-HOLE-EDGE-PAGE` from the rule and the table, and change the test `mold_hole_edge_stays_unchecked_until_its_page_is_read`.
- The ratios: `data/mold/rules.json`, with the expected values in `crates/mold/tests/hole_edge.rs`.
- The lean: `LEAN` in `crates/mold/src/hole_edge.rs` and the row in `docs/mold.md`.
- A new filled grade: `glass_filled: true` in its row.
- The names `glass_filled` and `threaded_faces`: they are in saved settings and in MCP calls, so a new name needs an alias.
