---
issue: 1084
summary: "The ways to hold each setup are a data file with a source per row, matched against the plan's geometry; the vise width is a setting"
---

## CamCraftLabs#1084 - ways to hold each setup

**Decided.** The table of holding methods is one data file, `data/machinability/hold-ways.json`,
one row per way (`id`, `name`, `when`, `suits`, `watch`, `source`, `source_checked`, `pages`), in
the order the advice offers them, and `src/holdways.rs` checks it like the rules check their
sources (a unique id, a known condition, a source whose pages line up with its books). Each setup
of the plan is offered at most three ways (`MAX`): the first matching rows in table order, each
with a reason from this part's geometry and the row's one watch. Round stock (a cylinder with the
whole part inside it, not a boss) is offered the round ways first: a chuck or collet before V jaws
when the axis points along the tool, V jaws before the chuck when the part lies across it. The advice is
information, not a finding: the score, the verdict and MACH-HOLD do not change. The vise size is
the new setting `vise_width` (default 101.6 mm, 4 in; a 6 in vise is 152.4 mm): a setup is offered
a vise while the two gripped faces are no farther apart than it. The ways show in the CLI text and
Markdown, the page, the shop report (a *How to hold* section between the settings and the
findings), the plugin panel and JSON (`hold_ways`). The four test parts
(`plain_block`, `low_plate`, `round_bar`, `through_holes`) are written by
`tools/step-reader/make_parts_hold_ways.py`, are not in `expected.json`, and
`crates/machinability/tests/hold_ways.rs` writes the machinist's answer for each before the code
that computes it.

**Why.** The issue asks for a short "How to hold it" per setup, from the geometry the plan already
has, with no new claim about holding force: no number without a source that was opened. The rows
carry the pages read in Carr Lane, Hoffman and Fitzpatrick (and the Saunders *Fixturing Recap
Series* items the owner named, with the series link in the docs); the thresholds that no book
prints are ours and are named below. One file (not one file per row like `rules/`) because the
table has no weights and no second half to split it from, and `rules::fill` has nothing to fill.

**The plan agrees with the advice.** The plan's own line takes the same pair, not the first one that
works. A pair farther apart than the vise is the new hold `wide_vise` (`faces`, `gap`) in
the JSON of `setup_plan`: the line says how far a vise must open. It counts as a way to hold, so
MACH-HOLD and the score do not depend on the vise. The round face of round stock is a surface of
the stock, so the plan does not list it as cut while a setup looks along the axis (unless
`machine_stock_faces` is set). From the sides only, the score takes points off for that face, so the
plan lists it. A face that no setup finishes alone is listed by each setup that cuts a part of it,
and a setup that cuts the round face is never offered a chuck or V jaws. Before this the plan said that a setup cuts
the same face that the advice gripped. The number of setups does not change.
The stock is a block or a bar, not both: when the round face is the surface of the stock, a flat along
the bar is cut, although it lies on the box round the part. The score does not count it (as before).

**The order of the setups counts.** A side that a later setup cuts is not there yet, so the plan's line
and the advice do not grip it. They take another pair, or say that the stock is still on those sides:
the hold `stock` in the JSON, and the way `raw_stock`. MACH-HOLD does not depend on this. The face
to sit on may be cut later, because the stock under it is as flat.

The line of a part that sits on a face no longer names screws through its own holes, and names
tape, glue and vacuum for a thin part only; the line of a pair that is too wide says that the
vise is too small for the parallel faces, because V jaws or soft jaws may still fit. Advice that
could be wrong at the machine is left out.

**Dropped.** A finding for a part that is too wide for the vise (the issue says that the advice does
not change the score). A setting for the opening of the vise (no source
gives one; the advice takes it as at least the jaw width, states the distance and says to check it). A finding for a part with no way to hold beyond MACH-HOLD (the advice repeats it
otherwise, and MACH-HOLD already fires). The web page's options (`vise_width` is CLI, MCP and the
plugin dialog; the page keeps its current options until the owner asks). `suits` is the row's
general "when it suits" text and is shown in the docs table, not in the panel (the panel shows the
reason from this part, which is shorter).

The conditions, with the choices that no book numbers:

- `vise_pair`: of all pairs, the one with the smallest opening, but not a small one when another has
  more contact (`src/pair.rs`). The smallest opening alone gripped a plate that stands on its end by the
  top of a 6 x 6 mm boss. So a pair gives way to one with more contact (pairs near each other in the same
  two planes count together, so a slot through a side does not make it small). How much more depends on the pair:

  | The pair that gives way | to one that the vise takes | to one too wide for the vise | to one that a later setup cuts |
  |---|---|---|---|
  | low, solid, and touches 3/4 of the part along the jaws and 1/5 of its height | more than 2 x the contact | never | never |
  | low, and touches 1/5 of it | any more | more than 4 x | more than 4 x |
  | any other | any more | any more | more than 2 x |

  The contact is the area where the two faces lie opposite each other, from their triangles
  (`src/overlap.rs`), not the box round it: most of that box is air for the top of two crossed ribs, and
  a plate was gripped by rib tips 2 mm wide. *Low* means no higher above the end that the part stands on
  than the jaws are apart: the length is what the faces touch there, without the gaps between them.
  *Solid* means that the contact fills half of the box round it, because the area alone still lets the
  tips of 5 mm ribs win over the sides of a thin plate.
  Contact counts as far as there is material behind it: the share of the way from jaw to jaw that is air
  is taken off (`Overlap::between`, exact from the triangles). A pair is *hollow* when less than 2/3 of
  that way is material and less than 1/3 of the contact has material all the way: two thin walls or fins,
  which the jaws bend inwards. Hollow pairs are left out when this vise takes a *firm* one: low, over 1/5
  of the height, and not hollow. So a housing on its end is held by its closed top and its rim, with the
  walls upright between the jaws, a U-bracket by its two solid sides, and a heat sink by the ends of its
  fins. An open box with thin walls that lies flat has no firm pair and keeps its hollow one. Both
  numbers are needed: a heat sink with 4 mm fins is 58 % material and a
  15 mm plate with a thin rim 63 %, but the plate has material all the way behind 3/5 of the contact and
  the sink behind 1/5. The material is that of the finished part: stock that a later setup takes out from
  between the walls is not counted.
  When a small pair gives way to one that is too wide, the plan's line gives the opening, and no soft
  jaws are offered on the boss.
  When a pair is the only one, it stays, so MACH-HOLD does not depend on this. Of two pairs with the
  same opening, the one with more contact counts, and of two with the same contact the lower one. The
  3/4, the 1/5 (of the length and of the height), the half, the 2/3, the 1/3 and the factors are our
  own numbers.
  The reason gives the area when the faces fill less than 95 % of the box round it. When the jaws touch
  less than 1/5 of the height of the part, it also says so and to check that the part cannot tip. There
  the lands between the grooves of one side count together, as they do in the choice of the pair. The
  gaps between them do not count as touched.
  Lands count together when the stretch from the lowest to the highest is no higher than the jaws are
  apart, or when the lands fill half of it (`reach` in `src/pair.rs`). Counted at any height, the tips of
  five 4 mm fins won over the sides of a 90 x 70 x 12 mm plate on its end, although the jaws close on one
  of them; and two pads 144 mm apart passed for a grip over the whole height, so the words about tipping
  were lost. Dropped: only the half, because the two flanges of a beam that lies flat, 40 mm high, then
  counted one by one and the beam was held by its ends. This rule has no new number.
  Dropped: the contact without a look at the material, because it took two 2 mm walls with 36 mm of air
  between them over the rim of a housing. Only the contact with material all the way, because a cooling
  channel through a mold half then made it ask for a larger vise. The largest contact alone, because it
  takes a wide pair of full height over a low pair along the whole part. The 3/4 at any height, because
  it gripped a plate on its end by a 6 mm rib across it, 47 mm up. Any more contact for a pair that is too wide, because a plate that fits the vise by its
  long sides was told to use a larger one.
  A part longer than the jaws is still
  offered the vise, with its ends named.
- `step_jaws`: the part is at most 4 x `min_grip` tall (Carr Lane p. 334 says "short workpieces"
  without a number). A comparison with the part's width made almost every block "low".
- A part that is lower than `min_grip` by the tolerance of MACH-THIN-PART gets no jaws, V jaws or chuck when it has a face
  to sit on. One with no such face keeps its pair: the mesh of a round bar is a little thinner than the bar.
- The face to sit on is at least `min_grip` wide at its narrowest, and the part does not overhang a
  box drawn round it along one of its own straight edges. A round face has none: there the box lies along
  a flat side of the part. A round edge is measured as the arc (`src/foot.rs`). Measured as the chords
  of the mesh, up to 0.05 mm inside the arc, a disc with a flat in its top overhung its own bottom, and
  MACH-HOLD said that nothing holds it. A box at any angle was tried and dropped: it lost the
  MACH-HOLD of two stored parts whose boss hangs over the side that they lie on. The plan's line, MACH-HOLD and the advice share
  this check (`plan::seat`). Before, both were read along the file's axes: a strip 2 mm wide passed
  for 3 mm of grip when it lay at 45 degrees, and MACH-HOLD was silent. A turned part
  now gets the MACH-HOLD of the same part lying straight: it can gain one, and it loses one that
  only the turn had caused. The advice also wants the whole part inside the
  convex outline of the face; MACH-HOLD does not, because a corner that stands out is no reason to
  say that a part cannot be held.
- `v_jaw`, `chuck_collet`: the cylinder goes round about 300 degrees or more (`cyl`'s own reading) and
  is at least `min_grip` long. The setup must not cut it, and a flat or slot that it cuts along the
  round face must stay `min_grip` away from the end that is held (V jaws under a lying bar: above its
  middle), or the tool meets the jaws.
- `soft_jaws`, `toe_clamps`, `stock_left`: a side leans up to 30 degrees and has nothing in front of
  it. Two uncut sides that face apart within about 25 degrees of the jaws' direction are opposite.
- `own_holes`: at least two holes, because one screw lets the part turn, all finished by earlier setups.
  When this setup or a later one still cuts the wall of a hole, that hole does not count: the tool
  would meet the screw, or the hole does not go through yet.
  Nothing of the part may lie in the hole or over it: two blind holes on one line, one from each side,
  read as one hole. The reason gives the smallest diameter, because no source gives a limit for the screw.
  The flat face round each hole on the tool side must stay: the screw heads stand on it, and a
  setup that faces it would run the tool into them.
- Jaws and edge clamps meet the outermost points of the part: an uncut boss behind the cut sides
  of a block is no side for them (`src/outline.rs`).
- `soft_jaws`: the opening is measured square to the two uncut sides, not across the narrowest part.
- `plate_clamps`: the setup leaves the top or two opposite edges for the clamps, and the part is
  wider than the vise at its narrowest (however it is turned), or the
  closest two opposite sides that stay uncut are farther apart than the vise.
- `tabs_frame`: the part's smallest size is under `min_grip`. It is measured along and square to the
  part's own flat faces and axes, so it does not depend on how the part is turned in the file. It ranks last, because a frame of stock
  is decided before the part is cut.

**Cost to change.** Another way is one row in the data file and, if its condition is new, one
constant and one arm in `holdgeo::offer()`. Another surface (the web page) is one option field and one
render call. Raising `MAX` or the round-first order is one function each.
