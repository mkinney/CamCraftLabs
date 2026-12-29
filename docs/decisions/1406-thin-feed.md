---
issue: 1406
summary: "casting practice, part A, point 5: new note `CAST-THIN-FEED` (sand, permanent mold and Zamak; no points) for a thin section that no feeder stands on or near, with the advice to pad it thicker, one founder's practice; the relief pocket is not in it and stays open, because no source in the record shows it; the thin share is our own choice, the reach is the feeding distance in aluminium of `CAST-RISER`"
---

## CamCraftLabs#1406 - A thin section far from a feeder: pad it thicker

**Decided.** A new rule, `CAST-THIN-FEED`, for `gravity-sand`, `gravity-permanent` and `zamak-gravity`. It is a note, takes no points and changes no verdict. It gives one note for the thinnest section that is under `thin_below_share` of the section of the thickest feeder place and has no feeder on its face or within `fed_within_sections` of that feeder's section. The note names the place, the wall, the face and the thickness under which a section counts as thin, and advises to pad the section thicker, all the way up to the feeder. In the review of CamCraftLabs#1527 a pad on only the far end left the thin strip in between with its note, and got `CAST-RISER` notes of its own (CamCraftLabs#1539).

The places for a feeder are those of `CAST-RISER`. A part with no thick section has none, and the heaviest place that a feeder can stand on takes their place, so the rule can speak where `CAST-RISER` is silent.

**Why.** A casting should freeze from its ends towards the feeder (docs/decisions/1406-casting-practice.md), so a thin end that freezes first is no fault, and the text says so. What the note adds is that the feed metal may not reach all of a thin section that is far from the feeder. Under the issue's own rule, a limit without a second source is advice, never a finding with points.

**Source.** [A Gravity diecasting journey Part 3: Complex and hydraulic](https://youtu.be/KUJDB1jnomg?t=371), video by olfoundryman, at 6:11: a thin edge padded thicker so that the feed metal could reach it. Read on 2026-12-26 by its automatic subtitles; the video was not played, and it was not read again when the pocket was taken out.

**Left open: the relief pocket** on the far side of a thin part that has no feeder. The first version of this work gave it as the founder's practice, but no place in the record shows it. It needs a source that shows it. That version also did not say how large a pocket may be: in the review of the PR (2026-12-28) a larger pocket on the test part got a `CAST-RISER` note of its own, as a place that freezes last.

**The reach.** `fed_within_sections` of 2.0 is the feeding distance in aluminium of about 2 x the section that `CAST-RISER` cites (Chastain p. 105) and `CAST-JUNCTION` uses too.

**Our own choices.** `thin_below_share` of 0.5: no source gives when a section counts as thin. To use the aluminium feeding distance for this rule, and for Zamak too, is also our own choice (CamCraftLabs#1539). One note per part, the thinnest place.

**The way through the metal (CamCraftLabs#1537).** At first the distance was only a straight line from the feeder, so a part that gets thicker in steps towards its feeder got the note. Now the rule also follows the widest way through the metal. It is silent when that way is no longer than the reach up to the thick metal under the feeder, or when the metal gets thicker on it early enough and gets clearly thinner nowhere. No limit in the data changed. A plate of one thickness up to the feeder still gets the note, also with a rib along it or a short step before the block.

Our own choices, with no source:

- Thicker is 1.25 times (the 0.8 of `cast_path`, turned round); less than that counts in part. It has to last for twice the thin section or up to the thick metal.
- The thin run is no longer than the thicker metal after it and the reach of the feeder together. Without this limit a step 10 mm long silenced a plate of 300 mm.
- Metal under twice the walls beside it is the place where they meet and no thicker section. The largest circle in a T of equal walls is 1.25 times the wall, and 1.75 times with fillets as large as the wall.
- Thick metal counts as the feeder's only when no thinner place lies between it and the feeder.
- The way starts within two voxels of the thin place, in metal that is at least 0.8 of its wall. Without this, a place right beside a step started in the thinner step, and one at the side of a plate found no start, so parts that get thicker towards the feeder still got the note.

**Known limit.** Where no way is found the rule speaks.

**Also here.** Tests that the core lift (`CAST-CORE-FLOAT`) and the thin sand (`CAST-THIN-SAND`) reach `check-part`, so another plugin such as MoldCraft can ask for them: `crates/mold/tests/mcp.rs` over the MCP tool and `crates/moldability-plugin/tests/check_part_casting.rs` over the plugin entry.

**Dropped.**
- **The relief pocket**, see above.
- **A second place in a video**, a feeder that had nowhere near enough metal: it says nothing about padding a thin section.
- **A second rule for the thin sand.** It is `CAST-THIN-SAND` (docs/decisions/1406-thin-sand.md).
- **A finding with points**, and **a note for every thin place**.

**Cost to change.** The shares are in `data/mold/rules/CAST-THIN-FEED.json`; a source for one changes a number and the text of `numbers`, in every language. The geometry is in `crates/mold/src/cast_thin_feed.rs` and `cast_thin_way.rs`.
