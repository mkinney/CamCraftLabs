---
issue: 1642
summary: "Machinability tries the other sides when a part cannot be made from the top and says how to rotate it; the default, the verdict and the score stay those from the top; \"can be made\" only after the whole check from there; a new JSON field `rotate`; the sides that are named were checked together"
---

## CamCraftLabs#1642 - Say how to rotate the part

**Decided by the owner**, as [the issue](https://github.com/mkinney/CamCraftLabs/issues/1642) records it: Machinability tries the
other sides by itself and says how to rotate the part, and the default stays the top. The word is "rotate the part", not "turn the
part" ([comment](https://github.com/mkinney/CamCraftLabs/issues/1642#issuecomment-8252714439)), so that nobody thinks of a lathe. Each
translation keeps clear of its own word for work on a lathe.

**When "can be made" stands.** Each side is tried with the check itself, with that side as its tool direction, so there is one way to
count what a tool reaches. The words stand only when that check finds no face out of reach, in whole or in part, and nothing that stops
the part. Else the text names the faces or the rules that stay. A side on which nothing was found to hold the part is named with that
warning, and a side with a hold comes before it.

**Only opposite sides make a pair.** One side, then flipped over, is what a person would do. Two sides that are not opposite, or three,
are "No single way up helps", with the sides that need a setup.

**Those sides are checked too.** They are named only after the whole check with exactly these sides, one setup each, and only as a
smallest set: each smaller set is ruled out by what a tool reaches or by a check. When that takes more than a few checks, no sides are
named and nothing is promised. When all six sides do not make the part, the text says so and names the rules that stop it.

**What a way leaves open is said last.** One side, or two opposite ones, can leave places out of reach (a round boss that is seen from the
side), or reach every place while something still stops the part (a slot that is seen from its end has sharp corners). Before the text names
any such way, the sets of sides are tried, and one that makes the whole part is named instead. This stands at one place in
`rotate/search.rs`, before all the ways that leave something open, so a new kind of way cannot go round it. When the sets were not all
tried, the text says so, and "cannot be made" is not said.

**What does not fit the machine is not possible on it.** With a machine travel, a side counts only when the part, as it stands with that side
up, is within the travel: its height within Z, its other two sizes within X and Y, either way round. MACH-TRAVEL ("cannot be made") asked
before whether the part fits in some orientation, so a bar of 498 mm that stood on its end in 350 mm of Z was only "costly", and the hint
advised it. Now it asks for each setup of the check, also for a part that is drawn upright, and the setups are chosen among the sides that fit
when there are such. "Costly" (MACH-NEAR-TRAVEL) stays for a part that fits with little room; the vise and the tool, whose sizes are planning
values, still only cost points. A tilted part counts when it fits in some orientation, as before. Each hint says in one sentence which sides
do not fit, also one that names a side; the JSON has them in `rotate.no_fit`.

**A side rates as the part really rotated.** The part's own frame and its stock block ([1212](1212-part-frame.md)) were found about the Z
axis of the file, whatever side was up. When all setups are from the right or the left, or all from the front or the back, they are now
found about that axis (`crates/machinability/src/stand.rs`). Before, a part with no two parallel sides could be "cannot be made" from
the front and "easy" when it was really rotated so. A check from the top, or from sides on more than one axis, is as before. The
score of two setups can still differ a little: the note that an edge needs the part turned splits its group.

**A limit on the work.** 60 seconds for all the sides together, 30 in the plugin (a run there has a fixed amount of fuel). What was found
by then stands, with the sentence that not every way was tried. A side is skipped without the whole check only when the check's own
functions already find something from there that stops the part.

**The result from the top stays.** Its score, its verdict and its findings in the JSON are the same as before; only `rotate` is new,
and it is absent for a part that can be made from the top. In it `needs` has the sides of "No single way up helps" (`sides`,
`directions`, `made`, `verdict`), and `complete` is false when the time was over or the sides could not be tried. The text, the pages and the report leave out the findings that go away when
the part is rotated and say how many they are. The words of the verdict are CamCraftLabs#1644.

**In the plugin it is a button.** SolidCraft limits the work of one run, so the panel has an entry of its own, `other-sides`, that runs
as a job and can be cancelled; it draws nothing before its answer, so the first result stays. SolidCraft takes 32 entries, and all were
in use: the entry `fix-relieve-side` made room. **Fix this** and **Fix chosen** still relieve to one side, and scripts call
`fix-finding` with the action `relieve-side`. A fix names a finding by its number, so it checks the part from the sides that the
panel shows, not from those of the settings; else a press after a check with another side up could change another corner. A run that names
its own `directions` is checked from these. The call of a script or an agent keeps nothing and takes nothing from the panel
([1631](1631-a-call-keeps-nothing.md)): the side of a click is not its own, and `other-sides` gives it the hint in the reply alone.

**Dropped.** A quick count of the reach alone for each side: it would be a second way to count, and it knows nothing of the hold, the
corners and the walls. Rotating the design: only the check is rotated.

**Cost to change.** Low: `crates/machinability/src/rotate.rs` and its texts. Readers of the JSON may use `rotate`.
