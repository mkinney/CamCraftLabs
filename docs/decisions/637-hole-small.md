---
issue: 637
summary: "machinability MACH-HOLE-SMALL: a hole under `min_drill` (new setting, 3 mm, `--min-drill`; the smallest tool's diameter when that is smaller) is a note, costly when it is also deeper than `max_hole_ratio` or the material is ISO M or S (our own choice); cites Bralla with the page not yet checked"
---

## CamCraftLabs#637 - MACH-HOLE-SMALL, a hole smaller than a practical drill

**Decided.** A new rule `MACH-HOLE-SMALL` and a new setting `min_drill` (3.0 mm, CLI `--min-drill`,
MCP `min_drill`, 0 = off).

1. The limit is `min_drill`, or the diameter of the smallest tool (`2 x tool_min_radius`) when that
   is smaller.
2. It is a note. It is costly when the hole is also deeper than `max_hole_ratio` x its diameter
   (after the material's own factor), or when the material is ISO group M or S (stainless steel,
   titanium, nickel alloys). That is the group that MACH-THREAD already calls tough;
   `Material::is_tough` now holds it for both rules.
3. The rule cites Bralla (2nd ed., 1999) with `source_checked: false` and no page in `rules.json`,
   so each finding says "(page not yet checked)".

**Why.** The issue gives the 3 mm limit and names p. 4.50 for it (and pp. 4.46 to 4.47 for the
smallest sizes that can be drilled and reamed). The writer of this PR had no copy of the book, and
the project's rule is that a page is marked as checked only by someone who read it. The book gives
one size only; when it is costly is our own choice, from the issue. The limit follows the smallest
tool because the issue asks for small holes to stay quiet for mold and die users, and that setting
is how they say so in the panel and on the page, which have no field for `min_drill`.

**Dropped.** `source_checked: true` on the strength of the issue text. A field for `min_drill` in
the plugin dialog and on the page: `max_hole_ratio`, its neighbour, has none either. Leaving out tap
drill holes: the small drill breaks in them all the same, so the finding names the thread instead.

**Cost to change.** To check the source: read the page, write it in `pages` of `rules.json` and in
the checklist of `docs/machinability.md`, set `source_checked`, and take the rule off
`PAGES_NOT_YET_READ` in `crates/machinability/tests/sources.rs`. The default is
`settings::DEFAULT_MIN_DRILL`.
