---
issue: 164
summary: "machinability rule sources: printed pages read from the books for all 13 book rules; Bralla and Boothroyd and Knight (not in the library) replaced by Chitale and Gupta (7th ed., 2023) and Davim (ed., 2008), which state the same guidelines; Machinery's Handbook 29th ed. and Altintas 2nd ed. kept with edition; thresholds unchanged, the differences listed as findings"
---

## CamCraftLabs#164 - machinability: printed pages for the 13 rule sources

**Decided.** Each of the 13 book rules in `data/machinability/rules.json` now names the book, its edition, publisher and year, and a topic, and `pages` holds the printed page of each book, read from the book itself. All 13 are `source_checked: true`. Two books that the rules cited are not in the library: Bralla, *Design for Manufacturability Handbook*, and Boothroyd and Knight, *Fundamentals of Machining and Machine Tools*. Each rule that cited them now cites a book in the library that states the same guideline:

| Rule | Was | Now | Pages |
|---|---|---|---|
| MACH-SHARP-CORNER | Bralla | Chitale and Gupta, *Product Design and Manufacturing*, 7th ed., PHI Learning, 2023: slots and recesses, corner radius of the cutter | 179-180 |
| MACH-SMALL-RADIUS | Bralla | Chitale and Gupta: corner radii to suit the cutter, larger tools | 179, 181 |
| MACH-UNDERCUT | Boothroyd and Knight | Chitale and Gupta: access of the cutting tools to the surface, recesses in holes | 176, 178 |
| MACH-SETUPS | Bralla | Chitale and Gupta: ease of location and clamping, minimizing set-ups | 180-181 |
| MACH-DEEP-NARROW | Bralla | Davim (ed.), *Machining: Fundamentals and Recent Advances*, Springer, 2008, ch. 8 (López de Lacalle and Lamikiz): tool deflection and tool slenderness | 234 |
| MACH-DEEP-RADIUS | Bralla | the same | 234 |
| MACH-THIN-WALL | Bralla | Chitale and Gupta: rigidity of the workpiece | 176 |
| MACH-SMALL-FEATURE | Bralla (first book) | Chitale and Gupta: slot widths to standard end mill sizes, larger tools are stronger | 179, 181 |
| MACH-THIN-CYL-WALL | Bralla (first book) | Chitale and Gupta: rigidity of the workpiece | 176 |

The books that were already cited keep their place, with the edition added: *Machinery's Handbook*, 29th ed., Industrial Press, 2012 (MACH-SMALL-FEATURE 816, 1122-1123; MACH-HOLE-DEEP 1064; MACH-HOLE-SIZE 868-875; MACH-HOLE-FLAT-BOTTOM 867; MACH-HOLE-SLANTED 1125) and Altintas, *Manufacturing Automation*, 2nd ed., Cambridge University Press, 2012 (MACH-THIN-CYL-WALL 130). Where the page names the topic in other words than the old `source`, the topic now uses the book's words (for example MACH-HOLE-FLAT-BOTTOM: the teat drill, which squares the bottom of a drilled hole).

A page is written as the bare printed number (`"1064"`), a range (`"868-875"`) or a list (`"179, 181"`), as `docs/machinability.md` asks; a finding shows `p.` for one page and `pp.` for a range or a list.

**Why.** A source that nobody can open cannot be checked; a substitute that states the same guideline can. Each cited page was read; the repository holds only the topic in our own words, no book text.

**Differences between the books and the rules (findings, rules not changed).**

- MACH-HOLE-DEEP: *Machinery's Handbook* p. 1064 advises a peck feed for holes deeper than 3 drill diameters; the rule and its `why` say about 5. The handbook 29th ed. gives no "special drill beyond 10 diameters" limit; p. 1125 (microdrilling) reduces the peck step down to a depth of 10 diameters.
- MACH-DEEP-NARROW and MACH-DEEP-RADIUS: Davim p. 234 models tool deflection as a cantilever, growing with L³/D⁴, but gives no depth-to-width limit; the rule's "about 4 times" has no number in the substitute. Davim p. 245 describes a 2 mm ball-end tool at 30 mm overhang (15 diameters) in a production mould, far past the rule's limit, with light cuts.
- MACH-HOLE-SLANTED: *Machinery's Handbook* 29th ed. has no section on drilling into an inclined surface. The closest statement is p. 1125 (a slender drill deflects when it starts on an irregular surface; pre-drill a centre or grind the surface first). Chitale and Gupta p. 178 states the guideline directly (the top and bottom of a drilled hole square to its axis, to keep the drill from breaking); the owner may add it as a second source.
- MACH-HOLE-SIZE: pp. 868-875 are the table of standard twist drill sizes; the page lists the sizes but does not itself say that another size is made by milling or boring.
- MACH-SMALL-FEATURE: no book in the library covers engraving; the substitute covers the slot width and the tool size only.

**Dropped.** Walker, *Machining Fundamentals* (Goodheart-Willcox, 2000): the library copy is a scan without a text layer, so it was not searched. Nee, Whybrew and Senthil kumar, *Advanced Fixture Design for FMS*: not needed, Chitale and Gupta pp. 180-181 cover setups. Keeping Bralla and Boothroyd and Knight unchecked: the owner does not have them, so the rules would never be checked.

**Cost to change.** If the owner gets Bralla or Boothroyd and Knight, a rule can cite it again: change `source` and `pages` for that rule and run `cargo test -p machinability`. Changing a threshold after a finding above is a separate change of the rule and its test parts.
