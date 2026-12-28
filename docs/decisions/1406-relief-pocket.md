---
issue: 1406
summary: "casting practice, part A, point 5, second half: new note `CAST-RELIEF` (sand, permanent mold and Zamak; no points) for a thin section that no feeder stands on or near, giving the relief pocket of one founder's practice on its far side; the core lift and the thin sand now reach `check-part`; the shares are our own choices"
---

## CamCraftLabs#1406 - The relief pocket on the far side of a thin section

**Decided.** The last check of part A, point 5, its second half; the thin sand is `CAST-THIN-SAND` (docs/decisions/1406-thin-sand.md). A new rule, `CAST-RELIEF`, for `gravity-sand`, `gravity-permanent` and `zamak-gravity`. It is a note, takes no points and changes no verdict.

A thin section that no feeder stands on or near freezes first, and the feed metal can be cut off from it. The founder's practice for such a place is a relief pocket: a small pocket of metal in the mold on the far side of the section, which feeds it as it freezes. The check takes the places for a feeder on the part (the thickest place when no thick section has one), and gives one note for the thinnest section that is under `thin_below_share` of the section of the thickest feeder place and has no feeder on its face or within `fed_within_sections` of its own section. The note names the place, the wall and the face, and gives the relief pocket or padding the section thicker as advice. When the part has no feeder at all the rule says nothing: `CAST-RISER` is the one that speaks for a thick section with no feeder.

The core lift (`CAST-CORE-FLOAT`) and the thin sand (`CAST-THIN-SAND`) also reach `check-part`, so another plugin such as MoldCraft can ask for them: a test in `crates/mold/tests/mcp.rs` over the MCP tool, and a test in `crates/moldability-plugin/tests/check_part_casting.rs` over the plugin entry.

**Why.** The issue asks for few and sure findings, and the relief pocket is the practice of one founder with no second source. Under the issue's own rule for all of them, a limit without a second source is advice, never a finding with points, so it is a note and takes no points. The issue puts the relief pocket among the checks of part A, not among the steps of the pour of part B, so it is a note and not a step of the tab **Pour**. The rule names the one thinnest place of the part, so a part gets a single note and the report stays short for somebody who casts for the first time.

**Sources, read on 2026-12-26.** Both are videos by olfoundryman, read by their automatic subtitles; the videos themselves were not played.
- [A Gravity diecasting journey Part 3: Complex and hydraulic](https://youtu.be/KUJDB1jnomg?t=371), at 6:11: a thin edge padded thicker so the feed metal could reach it.
- [Airport runway light frangible coupling](https://youtu.be/1L1RDNTR2n8?t=788), at 13:08: a feeder that had nowhere near enough metal.

The exact words "relief pocket" and "far side" are our own phrasing; they do not appear in the subtitles that were read. A further video that was tried returned a rate-limit error and could not be opened, so it is not cited.

**Our own choices.** `thin_below_share` of 0.5 and `fed_within_sections` of 2.0: no source gives when a section counts as thin or how near a feeder must stand. The reach of 2.0 follows the 2 x of `CAST-JUNCTION`, the reach of a feeder. One note per part, the thinnest place. The note severity, so no points. The name "relief pocket" and its description.

**Dropped.**
- **A second rule for the thin sand.** The first version of this work carried one; the thin sand is now `CAST-THIN-SAND` (CamCraftLabs#1461, docs/decisions/1406-thin-sand.md), so a second rule for the same practice would duplicate it.
- **A finding with points.** One person's practice with no second source is advice under the issue's rule for all of them.
- **Plaster and investment molds.** The issue is for casting in sand or a metal mold and says nothing changes for the other processes.
- **A note for every thin place.** One note per part, the thinnest, keeps the report short; the other places are of the same kind.

**Cost to change.** The shares are in `data/mold/rules/CAST-RELIEF.json` (`thin_below_share`, `fed_within_sections`); a source for a share changes one number and the `numbers` text there. The geometry is in `crates/mold/src/cast_relief.rs`, and the behaviour is held by `crates/mold/tests/cast_relief.rs`. The texts live in the fifteen `crates/mold/locales/*.json` files; each is keyed by the hash of its English, so a change to an English text means re-keying and re-translating it.
