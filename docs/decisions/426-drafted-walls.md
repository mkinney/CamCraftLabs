---
issue: 426
summary: "machinability drafted walls: a plane wall tilted 0.5 to 15 degrees about one axis towards a tool direction is a draft; at a stock tapered end mill angle (setting `draft_angles`, default 0.5, 1, 1.5, 2, 3, 5 deg per side, `draft_tolerance` 0.05) it is the new note MACH-DRAFT, else MACH-ODD-ANGLE; the walls of one angle and direction are one finding with all their faces (`drafted_rib`: 1 x MACH-DRAFT, score 98, was 4 x MACH-ODD-ANGLE; new `odd_draft_rib` at 2.3 deg: 1 x MACH-ODD-ANGLE); a rule's sketch once per page; the list's catalogue source is open (own rule until a page is read)"
---

## CamCraftLabs#426 - Drafted walls: one finding, MACH-DRAFT at a stock taper angle

**Decided.**
- A new rule **MACH-DRAFT** (note, our own rule): a plane face tilted from a tool direction of the
  settings by more than 0.5 degree (`angles::ALIGN_DEG`, as before) and at most 15 degrees
  (`drafts::MAX_DEG`), about one axis only, leaning towards that tool direction, is a drafted wall.
  Its draft angle is measured from that tool direction, not from the nearest axis: a wall also
  turned up to 0.5 degree in plan (not yet a compound tilt) is matched on its draft alone.
  At the angle per side of a stock tapered end mill it is MACH-DRAFT: "Drafted walls: 3.0 deg,
  4 sides, 12 faces: a tapered end mill of 3 deg per side from the top", with a new sketch of a
  tapered mill along a drafted wall (`data/machinability/pictures/MACH-DRAFT.svg`, drawn from
  scratch).
- The stock angles are a setting, `draft_angles` (default 0.5, 1, 1.5, 2, 3 and 5 degrees per
  side, the issue's list) with `draft_tolerance` (default 0.05 degree). Both are `Settings` fields
  with serde defaults and no CLI flag, like `max_through_floor_ratio`.
- Any other draft angle stays **MACH-ODD-ANGLE** (note, as a single tilt was), now saying that no
  stock tapered end mill has the angle, with the 3D-finish estimate of MACH-FREEFORM-FINISH for all
  its faces. A compound tilt, a tilt past 15 degrees and a wall that leans away from every allowed
  tool direction are not drafts and keep the old MACH-ODD-ANGLE findings, one per direction.
- **Merge.** The drafted walls of one tool direction whose angles are within 0.05 degree
  (`drafts::SAME_DEG`, the printed precision) are one finding listing every face and counting the
  sides (distinct normals) and faces. Each wall is matched with the stock angles before the merge,
  and only walls with the same match merge: 1.04 and 1.08 degrees are two findings (a 1 degree
  tool cuts the first, not the second), in either face order. The merge is in the check (drafts.rs), not in the grouping of
  CamCraftLabs#263, and applies to drafted walls only: no other rule's findings change.
- **Findings schema/output.** `drafted_rib` (six sides and top only) gives one MACH-DRAFT finding
  in place of four MACH-ODD-ANGLE findings; its score goes from 96.5 to 98 (one note, 2 points:
  MACH-DRAFT scores as every other note does, e.g. a stock MACH-EDGE-ROUND), and its expected range
  moves from [95, 98] to [97, 99]. The new test part `odd_draft_rib` (2.3 degrees) gives one
  MACH-ODD-ANGLE finding with its twelve faces, score 98. No other part's expected findings change
  (none has a draft of at most 15 degrees).
- **Sketch once per page.** `card::cards` puts a rule's sketch on the first finding of the rule
  only; the other cards of that rule carry an empty `sketch`. The static page and the browser page
  both read it, so each rule's sketch shows once on a page (pinned by `tests/drafts.rs` on the
  HTML page; `tests/cards.rs`, `machinability-web/tests/parts.rs` and `web/test.mjs` follow it).
- **Test part.** `odd_draft_rib` is written by `tools/step-reader/make_parts_plain5.py` (Python
  standard library, the STEP writer of `make_parts_plain.py`). Its SolidCraft script
  `tools/solidcraft-parts/odd_draft_rib.json` is committed but was not run (no SolidCraft on the
  job's machine), so the part is on `AWAITING_OUTPUT`. The same script at 3 degrees gives the
  22 faces, 52 edges and (within 0.2 mm³ of 111 701.7 mm³) the volume of SolidCraft's
  `drafted_rib`.

**Why.** A drafted wall is cut from the top in the setup of the rest of the part by the side of a
tapered end mill; MACH-ODD-ANGLE's advice (tilt the part) was wrong for it, and one finding per
side with the same sketch four times was noise (the issue). 15 degrees is our own bound: the stock
list ends at 5 degrees, a molded or cast part's draft is a few degrees, and a face tilted further
is a sloped face, which MACH-ODD-ANGLE already handles; it is also past the 10 degree side reach of
`walls::SIDE_DEG` (CamCraftLabs#308) only by a margin a reader can see in one constant. Leaning
towards the tool matters: a wall that leans over is an undercut from that side, not a draft. The
merge needs the same tool direction, so a wall drafted towards the bottom of a flipped part is its
own finding.

**Sources (open; #426 stays open until this is done).** This is the one item of the issue that is
not met. The catalogue read and its angles are written in
[../machinability-426-owner-check.md](../machinability-426-owner-check.md), and a small data PR
then puts them into `rules.json` and closes the issue. The issue asks for the stock list to be a setting with sources. The job that
wrote this had no access to a tapered end mill catalogue or a handbook page (no web and no
library), and the project's rule is that a page is read, never recalled. So MACH-DRAFT is an own
rule in `rules.json` and the default list is the issue's, unsourced. To close this: read a
published tapered end mill catalogue (the angles per side it stocks) or a handbook table of taper
degree end mills, write its title, edition or web address, page or section and the read date into
MACH-DRAFT's `source` and `pages`, set the default list to the angles it lists, and add the rule's
row to the checklist of `docs/machinability.md`. No Autodesk, HSMWorks or Fusion material.

**Dropped.**
- A general merge of every rule's findings with the same value: the grouping of CamCraftLabs#263
  already makes those one card, and a merge across features would hide distinct problems; kept to
  drafted walls, as the issue's guidance says.
- Merging the drafts in `groups.rs` (one problem with places): the issue asks for one finding,
  and the four places would still each get a dot and a Where line.
- No points for MACH-DRAFT (a graded 0): a tapered mill is still one more tool and a weaker cutter
  than a plain end mill, so it costs what a note costs.
- Making the odd draft costly: a single-tilt MACH-ODD-ANGLE was a note before, and the other
  single tilts keep that; changing it is a scoring question beyond the issue.
- A CLI flag or page field for `draft_angles`: not needed to pin the behaviour; a later change can
  add one.
- Citing a catalogue from memory with `source_checked: true`: against the project's source rule.

**Cost to change.** The bound, the grouping tolerance and the defaults are constants in
`crates/machinability/src/drafts.rs`; the rule text is in `rules.json`. Sourcing the list is a data
change plus the checklist row (the source tests then hold MACH-DRAFT to its pages). Running
`make.sh odd_draft_rib` under SolidCraft and taking it off `AWAITING_OUTPUT` stores its SolidCraft
output; `expected.json`'s two rows are the gate.
