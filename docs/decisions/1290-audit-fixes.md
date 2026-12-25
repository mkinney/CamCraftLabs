---
issue: 1290
summary: "The reviews of #1298: the pin advice waits for a proved-blind hole, \"the closed ends of a slot\", the overhang underside is no bottom, one cut wall is enough for the hollow hint, and the stainless note keeps only what to do"
---

## CamCraftLabs#1290 - the words and hints of #1298 after the reviews

**Decided.** The pin-depth fix of MACH-HOLE-SIZE waits for a face that closes an end of the hole
(`holes::has_closed_end`), not for "not proved through" (`holes::is_blind`), and its words ask
where the hole is blind. The slot fix of MACH-DEEP-NARROW and MACH-SLOT-DEPTH says "the closed
ends of a slot". The thicker-stock hint stays silent when a flat face that looks away from the tool
lies above the bottom, an overhang underside. The hollow hint speaks when any wall between the jaws
was already cut, not only when most of them were. The note of 303, 304 and 316 stainless keeps only
what to do; the MACH-MATERIAL group text says why.

**Why.** The two reviews of #1298 found each of these. A through hole whose rim the file splits
into two edges (`solidcraft/odd_hole`) was read as blind and got the pin advice, because
`is_blind` reads every hole that is not proved through as blind. "Drill the ends of a slot" was
said for a slot open at its ends, where a drill breaks out of the side and wanders. The
thicker-stock hint stood next to MACH-UNDERCUT on a plate whose foot undercuts it, and on a plate
with a channel in two sides, because the underside of an overhang counted as a bottom. A housing
with 1 mm walls and a 5 mm web got no hollow hint in its second setup, although the first setup had
cut half of the air between the jaws, because the old rule asked for more than half. The stainless
note repeated what the MACH-MATERIAL group text already says.

**Dropped.** A condition that gives the slot-ends half only when the ends are closed: the review
said "the closed ends" in the words is enough, and the rest of the sentence is right for those
slots. A threshold between one cut wall and most of them for the hollow hint: one is enough, and on
all 216 analyses of the stored parts no setup gains a hint with it. A new reason in the stainless
note: the group text carries it, and the note is shown beside it.

**Cost to change.** Each is one condition or one sentence. The blind check is one function in
`holes.rs`; the words live in two rule files and the ten language catalogs, where the English text
hashes into the id of the translation; the two hints are two functions in `hints.rs`. A later
change to a text gives it a new id, and the catalogs refuse the old translation until it is redone.
