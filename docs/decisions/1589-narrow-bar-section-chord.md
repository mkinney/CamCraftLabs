---
issue: 1589
summary: "On a narrow bar a short raised section in the middle is no wall for MOLD-WALL-VAR, by its height or by the bar's width at it: what is left of a bar's width over a section must have the share of a main wall by itself, unless it is at an end of the bar"
---

## CamCraftLabs#1589 - a short raised section on a narrow bar is no wall

**Decided.** Two rules of MOLD-WALL-VAR, one for each of the two measures that named the section.

- **The height: `rim::at_the_end`** (`crates/mold/src/wall_var/rim.rs`) asks the shorter of the two chords of `Skins::across_widths` -- along the nearest edge of the skin and square to it -- without one that has nothing of the part under either of its ends (`goes_on::beneath`). Where neither chord is left, or the skin has no outline, the least chord of `Skins::width` is asked, as before.
- **The width: `pad::without_pads`** (`crates/mold/src/wall_var/pad.rs`, called by `bar::without_widths`). The width of a bar is one region all along it. Where the bar is thinner the other way, those measures go or count with the thickness of the bar; over a section higher than the bar is wide they stay. The ones that stay, in groups of like thickness (`LIKE_MOST`), are now a wall only when they are at least 5 % of the wall measures by themselves (`pad_area_share`, the share of every main wall), or when the thinner bar does not go on past both sides of them. A bar goes on past a side when the nearest measure of its width there is in sight of the section through the part.

**Why.** The part of the issue, a section 2.13 mm high and 1.36 mm long behind a slope of 1.22 mm, on a bar 1.54 mm thick and 1.95 mm wide that goes on 2.7 mm past it, was named twice. Its height (1.54 to 2.13 mm): the least chord of the section's top cut a corner and ended beside the bar, so the section passed for the end of the part. With that repaired, its width (1.54 to 1.95 mm, 26.6 %) at 0.5 and 0.25 mm: the region of the width had 168 measures at 0.5 mm and passed the 5 % share by the whole bar, then lost all but the 17 over the section, about 3 %, and nobody asked for the share again. In that run the thin measures past the section were in the same region with the bar's thickness, so the share is asked of each group of like thickness. No new number is in the rule.

An end is left out of the new question because a thick end is a wall at any share (CamCraftLabs#1068, #1099). Asking for the share alone lost right findings on short thick ends of bars; the sweep below showed it.

**Measured.** `wall_var_bar_judge.rs` (ignored test `sweep`) makes 600 seeded bars and plates, narrow and wide, with sections high and low, short and long, upright and sloped, in the middle and at the end, and runs each at 1, 0.5 and 0.25 mm in `pp`. The judge knows only the drawing: the shorter side of each cross-section, the share of the surface, and whether a ball fits. It leaves out what is too near to a limit of the rule (168 of 1800 runs).

| | false findings (of 636) | missed jumps (of 996) |
|---|---|---|
| `main` | 51 | 11 |
| the chord rule only | 49 | 11 |
| both rules | 34 | 11 |

No jump lost its finding, and no part got one that had none. In the 18 families of the audit on pull request 1580 (2160 runs) only sections in the middle of a narrow bar change against `main`: six findings go.

**Dropped.**

- The share alone, also at an end: it lost right findings (above).
- Dropping the width of a bar wherever the same two side skins carry it elsewhere: a long section, or half of a stepped bar, is a real jump and has no other measure.
- The least chord of `Skins::width` alone, as on `main`: it cuts the corner of the section. Both chords of `across_widths`, as at bd2755ea: it lost the thick collar round a hole, the border round a window and the edge between two side walls (the review of CamCraftLabs#1580).
- Looking for the bar past the section in all regions and not only in the region of the width: no run of the sweep changed.

**Cost to change.** Both rules are local. Known limits: a section with 5 % of the wall measures or more is a wall as before, so the same section on a much shorter bar (12 mm or less before it) is still named; near 5 % the sample spacing decides. A short section with a slope can still be named by its height through the taper rules, and so can a short ridge on a wide plate (13 of the 34 false findings left); `main` has all 34.
