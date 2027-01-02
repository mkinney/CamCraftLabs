---
issue: 1644
summary: "The verdict of a part with a finding \"cannot be made\" says costly but possible with its way, not known, not in one piece, or impossible; possible only with a proven way for each such finding; score at most 69 then, else 39; new JSON field `outlook`; findings and the requirement stay"
---

## CamCraftLabs#1644 - Costly, but possible

**Decided.** The verdict of the whole part is no longer "impossible" for each finding that says "cannot be made". It is worked out in
one place (`outlook.rs`) from the findings and from what the search for other sides (CamCraftLabs#1642) already found:

- *Costly, but possible* stands only with its way, and only when each finding that stops the part has one: other sides up, a tilted
  setup along a slanted hole, wire EDM for a sharp corner that goes through, sinker EDM for one that is open to one end.
  An end of a corner is open only when it is proven (`cornerfree.rs`): no face has a point in the open between the two walls,
  right at the line of the corner, from its middle out of the part. So a ledge of 0.001 mm closes it as one of 1 mm does, and so does a bar less than
  0.05 mm beside it, where no wire has room. A
  curved face counts 0.1 mm earlier, because its mesh may lie that far off. What is not proven counts as closed, and a corner that is
  closed at both ends is *not known*.
- *Not known* names the rules that have no way. It is the answer whenever the shape does not show a way.
- *Not in one piece* stands for a closed room only: a closed shell inside another one, whose faces no tool reaches.
- *Impossible* stays for the block, the machine travel and a closed fold: no way of this list changes them. A bent sheet part is impossible
  only when a finding still stops it with the other sides up. Else it gets the answer of these sides, "costly, but possible" or "not
  known", and its score stays at most 10.

A place that a tool reaches only in part, a setup in which nothing was found to hold the part, and a hole that was not judged
(MACH-NOT-JUDGED) count as open too.

**Within the travel, as the part stands when it is cut.** With a machine travel, no way counts in which the part is larger than the machine. A
tilted part is measured on its corners: its height along the tilted axis within Z, and its two sizes across it within X and Y, either way
round, with one axis of the file level. A block of 90 x 200 x 50 mm with a hole at 45 degrees about X stands (200 + 50) / 1.414 = 176.8 mm
high, so with 120 mm of Z it gets no tilt and the verdict is "not known". The same holds when the machine tilts the part (`4axis`, `3+2`):
the directions that do not fit are left out, and the check says what is still open. A corner for EDM runs along a tool direction, and
only directions that fit count; no travel of an EDM machine is known to the check, so the one that was given stands for it. Without a
travel nothing is measured. MACH-TRAVEL itself still asks a tilted part only whether it fits in some orientation
([1642](1642-rotate-the-part.md)), so a part that nothing else stops keeps its plain verdict.

**The score.** The points off stay. With a way for everything the score is at most 69 (`possible_score_cap`), so it is never
"moderate"; in every other case it is at most 39 as before, and 10 for a bent sheet part. Three examples by hand:

1. A block with a square window through it, in aluminium: 4 equal sharp corners cost 25 + 3 x 5 % x 25 = 28.75. 100 - 28.75 = 71.25,
   over 69, so **69**: "costly, but possible; wire EDM for sharp inside corners". In ABS, which does not conduct, no way is known: **39**.
2. The plate with 72 sharp corners and one thin wall: 25 + 25 % x 25 = 31.25 for the corners and 8 for the wall, 39.25. **60.75**, with
   the same verdict.
3. A block with one slanted hole of 10 mm, 52.4 mm deep: 25 for the face out of reach and 8 for the depth, 33. **67**: "costly, but
   possible; 1 setup: top-front; the part tilted for a slanted hole". With 4 axes or 3+2 the machine reaches it, and the score is 92.

**Axes.** The setups are counted for a 3-axis mill, the default. With a 4-axis or 3+2 machine chosen the check has its directions
already, so its own number counts. "1 or 2 with 4 or 5 axes" is a hint from the issue and no check.

**What others read.** The analysis JSON has a new field `outlook` (`kind`, `setups`, `ways`, `open`), absent when nothing stops the
part; `rotate.outlook` has what the other sides give. The reply of the plugin's `other-sides` has `score` and `verdict`. The findings,
their severities, `setups` and the requirement `no "cannot be made"` are as before.

**A kept answer.** The plugin keeps the answer of the other sides with a hash of what it was made from: the part, the settings as they
apply (design intent, stock, machine, directions, threads) and the version of the plugin. A new rating takes the answer only with the same
hash; else it has its own score and verdict, and the button asks again. A panel of an older version has no hash, so its answer is not used.

**Why.** "Impossible" was said of parts that a shop makes each day with a second setup or a wire, and a reader who trusts it gives up. A
wrong "possible" costs more than a "not known", so the burden is on the way. That EDM works on what conducts, and that its wire is
fed through the part: Wikipedia, [Electrical discharge machining](https://en.wikipedia.org/wiki/Electrical_discharge_machining), sections
Generalities and Wire EDM. That a wire needs a corner that goes through is the condition of the issue.

**Dropped.** A new severity for the findings: requirements and reports count them. A second search for sides: the one of CamCraftLabs#1642
is used. A way without a check, such as "a T-slot cutter may do it": the room for it is not measured. No cap at all for a possible part: one
slanted hole would be "moderate". A look at one point 0.05 mm beside the corner, alone: a ledge of 0.03 mm passed below it. To call every metal corner possible: an edge that is covered at both ends has no way in.

**Cost to change.** The cap is one number in `rules.json`. A new way is one value of `Way`, its words and its proof in `outlook.rs`. Scores of
older reports of parts with a finding "cannot be made" can be up to 30 points lower than today's.
