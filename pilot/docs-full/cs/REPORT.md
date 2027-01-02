<!-- provenance: report of the full docs translation run (xlate-cs-job); made by the driver, our own text. -->
# CamCraft docs in Czech: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `8384d13d6b`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/cs` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/cs/user-guide` and `pilot/docs-full/cs/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

6. A third meaning read of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages where it found a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3 (read 2: 9 class A in 5113 warning segments, 0.18 in 100). It was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 1 / 4 (5) | 1 / 3 (4) | 0 / 1 (1) | 2 / 16 |
| site/content | 4726 | 4726 | 0 | 34 / 63 (97) | 8 / 14 (22) | 6 / 23 (29) | 3 / 273 |

The first version of this table had 4697 accepted and 29 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English, so no segment was open before read 3. The column "Read 3" has
only what the readers named; the repeats found by a search are below.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, not separate `claude -p` runs: that command was not permitted in the session.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a failure word; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side (`climb`,
  `conventional`, `left`, `right`, `inside`, `outside`, `above`, `below`); a sign; a limit; a clamp, a jaw, a spindle, a
  rapid, a plunge, a retract, a clearance, an offset, a collision or a gouge. That is 3505 of the 5227 segments with words
  (295 of `docs/user-guide`, 3210 of `site/content`), in 44 parts of about 80, one reader for each part.
- **The readers' log:** each reader had `rules.md` and a list of 21 returning errors (from the reports of the other
  languages, and usual mix-ups of shop terms), and wrote for each segment the critical English words and the Czech words
  that carry them. A script checked that no segment is missing and that the Czech words are in the text. For four parts the
  closing messages of the reader did not agree with each other, so a second reader read them: one more finding, of class B.
- **Test of the readers:** a script put 24 faults (a lost "jen", before/after, above/below, must/can, at least/at most and so
  on) into copies of 2 parts in which the readers had found nothing. The readers found 23 and named nothing else. Missed: a
  lost "jen" in a text about file names. These faults are plainer than some real ones.

| Read 3 (segments) | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 6 | 24 | 30 |
| Same faults in other segments, found by a search | 6 | 23 | 29 |

Each correction was compared with the English before it was applied. None was rejected; some got other words than the reader
proposed. All went through `plan` and `apply`, and none was refused by the checks. With the search, class A is 12, more
than 10, so there was a fourth read.

- **A, overrides (6):** feed and rapid overrides set low were *nízké korekce*, small corrections, which can mean nearly full
  speed. Now the override is on a low percentage.
- **A, dry run (5):** *zkušební běh* is a trial run and can be a test cut. Now *běh naprázdno*, also on the glossary page.
- **Clearance as a height (28, one of them A by its reader):** the clearance height was *bezpečná vzdálenost*, a distance. Now
  *výška bezpečné vzdálenosti*, the words that most pages already had. Real distances (holder, clamps, protected items) stay.
- **B, "holds the post" (13):** *pozastaví* and *zadrží* read as a delay. Now *blokuje*.
- **B, clamp codes of a rotary axis (2):** *upnutí*, which reads as clamping the part. Now *zpevnění (zablokování brzdou)*.
- **B, single ones (5):** a spindle encoder as a speed sensor; air as an air cut; a square rim as a rectangular one; the general
  form of a message as a shape; a SolidCraft component as a part.

**The review comment on the pull request** is answered too, in 32 more segments that are not counted above: the page error of
`agie-wire-edm.md` (a heading and the reference to it have the same words now); the English names of the turning operations,
2D Contour, 2D Chamfer, the multi-axis kinds and Deburr stand beside the Czech in 27 segments; flutes of a tool are *břity*; a
component of a tool assembly is *díl*.

## Read 4

New readers read the 474 listed segments of the 8 pages with a class A fault (AI agents, MCP, proving out, first continuous
4-axis part, install, model to machine, laser, glossary) and the 79 segments that read 3 had changed on other pages. That is
553 segments in 7 parts, after the corrections of read 3, with the same log and check.

| Read 4 (segments) | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 0 | 1 | 1 |
| Same fault in other segments, found by a search | 0 | 17 | 17 |

The fault: the machine that is mounted in the project was *připojený stroj*, a connected machine. Now *nasazený stroj*, which
other pages already had. These 18 corrections were checked by the tool and by the agent that ran the read, not by one more
reader.

**Not read a third time:** the 1722 segments that the script did not list. This is not a native review. **For the native
reader:** a mounted machine is also *namontovaný*, *osazený* or *načtený* on some pages, and the lead angle is *předstih* or
*předklon*; the words are not uniform.

## Corrections after the last review (2026-12-24)

The review of `e04a48f0` left 1 SHOULD-FIX and 3 NIT. Each was compared with the English first. 22 segments changed, all
through `plan` and `apply`; no more readers read them.

- **Two lists of operations** (`995f327f`, `0c359ef0`): each operation has its English name, the one that the app shows, with
  the Czech in parentheses.
- **Headings of operations** in the same form: the 8 that the review named, and 9 more with the same fault, found by a
  search: Bore, Face, Slot, Trochoidal slot, Thread, Drill, Wire Contour, Laser Profile and Waterjet Profile.
- **The clamp of a tool holder** (`063b7502`, `a7043088`) was *upnutí*, the word for a setup. Now *způsob upínání*: in the app
  it is the kind of clamping, for example a shrink-fit holder.
- **Dry run** (`42586be9`): *běh naprázdno*, as on the other pages.

## Glossary flags kept, with the reason

- `docs/user-guide` f92855f84ac8181f: "component" is an element of a SolidCraft design here, apart from "part"; the glossary word "součást" is the part on this page, so "komponenta" stands.
- `site/content` c39cab9d39277395: "air" is the space outside the stock here, not an air cut (řez naprázdno), which on this page is the test run. (other sense: air)
- `site/content` 400c6ff9d28f031e: "component" is a piece of the tool assembly; "součást" is the workpiece on these pages, so "díl" stands. (other sense: component)
- `site/content` 11ea814649d84283 (new flag, multi-axis): a list of operation names with the English name first; "víceosové hrubování" and "víceosý obrys" say the same as the glossary word.
- `docs/user-guide` 0a6aaadf6b265acc: "Contour" occurs only in "Wire Contour", the name of a CamCraft operation, which stays in English; the segment has no generic contour to translate as "obrys". (other sense: contour)
- `docs/user-guide` cb966ab62d2d3a45: Already uses the glossary word: "v dráze" is the locative singular of "dráha" (h changes to z); the checker missed the inflection.
- `docs/user-guide` 1a69306e02bb8a5b: Already uses the glossary word: "úroveň dna" has "dna", the genitive singular of "dno"; the checker missed the inflection.
- `docs/user-guide` ff68ce31c13bea25: 'rotační osy' is the genitive of the glossary word 'rotační osa'; the checker missed the inflection.
- `docs/user-guide` 3bed715e9c69615e: 'na dráze' is the locative of the glossary word 'dráha' (h changes to z); the checker missed the inflection.
- `docs/user-guide` b6b24fd44f7a4da5: 'osu B' and 'přímky os A a B' are inflections of 'osa', and 'rotační osy' is the genitive of 'rotační osa'; the checker missed them.
- `docs/user-guide` a1e4c53dbf2fcac3: 'na ose B' is the locative of the glossary word 'osa'; the checker missed the inflection.
- `docs/user-guide` a546f03ca0b7cfef: 'středy rotačních os' has the genitive plural of the glossary word 'rotační osa'; the checker missed the inflection.
- `docs/user-guide` f003271c7e599d2d: 'přímka osy A' has the genitive of the glossary word 'osa'; the checker missed the inflection.
- `docs/user-guide` 8855d943241e38d5: 'U díry' is the genitive of the glossary word 'díra'; the checker missed the inflection.
- `docs/user-guide` ea95bc3366c1cd12: The text already uses the glossary word: "v jedné ose" and "v ose Y" are the locative of "osa", which the checker missed.
- `docs/user-guide` fe7ba3a7c85d0e28: The text already uses the glossary word: "zastaralé dráze" is the locative of "dráha" (h changes to z), which the checker missed.
- `docs/user-guide` 32bec2cd861f459a: The text already uses the glossary word: "os" in "barvy pohledové kostky, značky, os a zvýraznění" is the genitive plural of "osa" (axis), which the checker missed.
- `docs/user-guide` 1d654797e653283c: "feed" here is a kind of move (cutting move, next to rapid and plunge), not the feed speed; "posuvová rychlost" would name a speed value, so "pracovní posuv" stands. (other sense: feed)
- `docs/user-guide` 01c660d77a6e4e2a: "os" in "trojici os" is the genitive plural of the glossary word "osa"; the checker missed the inflection.
- `site/content` e4c4891e150cf735: rotary: the text already uses the glossary term in the instrumental case, 'operace s rotační osou' (rotační osa); the checker missed the inflection.
- `site/content` fa958180d24fa016: offset: here always the work offset G54 to G59, in Czech 'posunutí počátku'; the glossary word 'ofset' is noted for the parallel shift of a curve or path and would be wrong here. axis: the text already uses 'osa' in the instrumental case, 'nepohybují žádnou osou'; the checker missed the inflection. (other sense: offset)
- `site/content` cc49d7569c09dbb5: The text already uses the glossary word: "slova os" has "os", the genitive plural of "osa", which the checker missed.
- `site/content` f179920751f54150: The text already uses the glossary word: "podle písmen os" has "os", the genitive plural of "osa", which the checker missed.
- `site/content` 1fc876dddbe85cb4: "rotary" is already translated with the glossary term: "rotační osu" is the accusative of "rotační osa".
- `site/content` 0a44881de2e01792: Both terms already use the glossary words: "rotační osu" (accusative of "rotační osa") and "osy X a Y", "osu Z" (inflections of "osa").
- `site/content` 6b347c80fb948c44: Both terms already use the glossary words: "pojezd osy" (genitive of "osa") and "rotačních os" (genitive plural of "rotační osa").
- `site/content` 1e29aa6053c18a2b: "axis" is already translated with the glossary term: "na každé ose" is the locative of "osa".
- `site/content` 79efa7162a8a2d76: Both terms already use the glossary words: "osy stroje", "lineární osy" (inflections of "osa") and "rotační osy" (genitive of "rotační osa").
- `site/content` ab0483f88f0c5313: axis: already uses inflections of osa ("pro každou osu", "některé osy", "pohyb i osu", "v ose Y") that the checker missed.
- `site/content` 5fd8069a27540668: axis and rotary: already uses inflections of osa and rotační osa ("hodnot os", "v ose Z", "s rotační osou") that the checker missed.
- `site/content` c147ee6bc082a46a: rotary: already uses the instrumental of rotační osa ("práce s rotační osou") that the checker missed.
- `site/content` 15c4a1fabf3497d7: setup: occurs only in "Setups page", the name of an app page, which stays in English; no clamping is meant there. (other sense: setup)
- `site/content` df2998311c1c52c9: axis: already uses inflections of osa ("rychlost os", "v ose Z") that the checker missed; "3-axis" is part of machine names.
- `site/content` 432fd8fdc3779530: Already uses the glossary word: "v ose vřetena" and "mimo osu" are inflections of "osa" that the checker missed.
- `site/content` 5bd83b3f640ee811: Already uses the glossary word: "na postprocesované dráze" is the locative of "dráha" that the checker missed.
- `site/content` 941e86fdad4aa957: Already uses the glossary word: "s osou C" and "s osou Y" are the instrumental of "osa" that the checker missed.
- `site/content` 25bd01a5bd9d1b2a: "Drill" is the name of the CamCraft operation here ("osovou operaci Drill"); "vrták" means only the cutting tool and would be wrong. (other sense: drill)
- `site/content` 205845ad39e6503e: "Drill" is the name of the CamCraft operation that is refused off the axis ("operace Drill"); "vrták" means only the cutting tool and would be wrong. (other sense: drill)
- `site/content` 73971d885f41e660: Already uses the glossary word: "rotační osu" is the accusative of "rotační osa" that the checker missed.
- `site/content` 56c1106e17fc2006: "vůči dnu kapsy" already uses the glossary word: "dnu" is the dative singular of "dno", which the checker missed.
- `site/content` 5aa079c346253963: Already uses the glossary word: "osou" is the instrumental singular of "osa"; the checker missed the inflection.
- `site/content` 138302e2a5f1be23: Already uses the glossary word: "ose" is the locative singular of "osa" ("po jedné ose" = one axis at a time); the checker missed the inflection.
- `site/content` 9238f380c699927c: "air" stands only in the option label **Air test, spindle empty** and the printed header text "AIR TEST - ...", and "cut" only as the verb in that printed text ("NOTHING CUTS"); both stay in English by rule, and the air test is a run with an empty, stopped spindle, not an air cut (řez naprázdno). (other sense: air, cut)
- `site/content` 4c2fadb533901aa2: "axis-specific" is already translated with the glossary word: "specifické pro jednotlivé osy" uses "osy", the accusative plural of "osa", which the checker missed.
- `site/content` 52c916162b276ca2: "axis travel" is already translated as "pojezd osy"; "osy" is the genitive singular of the glossary word "osa", which the checker missed.
- `site/content` dc3e622965f0ecea: Already uses the glossary word: "pojezdy os" (axis travel) has "os", the genitive plural of "osa", which the checker missed.
- `site/content` dbb27a040b9a5ce3: "Cut" is a verb here meaning to machine one whole part ("obrobte"), not the noun for one cutting action; "řez" would wrongly suggest a single cut or cutting the part apart. (other sense: cut)
- `site/content` 70cd58ef387d6b3c: Already uses the glossary word: "Na rovném dně" is the locative singular of "dno" (floor), an inflection the checker missed.
- `site/content` 158334c20d548829: "Dnům" is the dative plural of the glossary word "dno" (Floors suit = Dnům vyhovuje); the checker missed the inflection.
- `site/content` a195c743ccb44321: The text already uses the glossary word: "rotační osu" is the accusative of "rotační osa"; the checker missed the inflection.
- `site/content` e5d16463c530232a: The text already uses the glossary word: "osy nástroje" is the genitive of "osa nástroje"; the checker missed the inflection.
- `site/content` da761162ae73c092: Already uses the glossary word: "os" (genitive plural) and "osu" (accusative singular) are inflections of "osa".
- `site/content` 32d8273ac35f35f8: Already uses the glossary word: "4. osu" is the accusative singular of "osa".
- `site/content` 2fa7aa67b84747a9: Already uses the glossary word: "po jednotlivých blocích" has the locative plural of "blok" (k changes to c).
- `site/content` e4a1bad4e51a8235: Already uses the glossary word: "s osou A" is the instrumental singular of "osa".
- `site/content` d930ee1fd264754d: Already uses the glossary word: "o ose A" is the locative singular of "osa".
- `site/content` 47de7fe1533581f4: 'nad osou' already uses the glossary word: 'osou' is the instrumental singular of 'osa'; the checker missed the inflection.
- `site/content` c56444039d0aa13f: 'na své ose' already uses the glossary word: 'ose' is the locative singular of 'osa' (and 'podél osy X' the genitive); the checker missed the inflection.
- `site/content` 079a49104cccb7d3: 'program s rotační osou' already uses the glossary term: 'rotační osou' is the instrumental singular of 'rotační osa'; the checker missed the inflection.
- `site/content` 737b3dddabafadeb: "dráze" is the locative singular of the glossary word "dráha"; the checker missed the h/z change.
- `site/content` 020c7735c0ccd353: "4. osu" and "4. osy" are the accusative and genitive of the glossary word "osa"; the checker missed the inflection.
- `site/content` 0549d9af614034b6: "plochu dna" already uses the glossary word: "dna" is the genitive singular of "dno" (floor), which the checker missed.
- `site/content` 0714c0f7f6d08f02: Already uses the glossary words, inflected: "s rotační osou" (instrumental of rotační osa) and "kolem osy otáčení" (genitive of osa).
- `site/content` 12e276d81e244b5d: Already uses the glossary word osa, inflected: "šest hrotů os" (genitive plural) and "podél dané osy" (genitive singular).
- `site/content` 9808c8afac8a61e8: "cut" is a verb here ("Before you cut metal" = start machining metal), correctly "obrábět kov"; the glossary noun "řez" means one cutting action or the material removed. (other sense: cut)
- `site/content` 41e4dfb9759cb3be: The text already uses the glossary word: "osy" in "hrot osy" is the genitive singular of "osa"; the checker missed the inflection.
- `site/content` 0f04209110757918: The text already uses the glossary word: "osu" is the accusative singular of "osa" (axis).
- `site/content` 6339ad1dab6691ea: The text already uses the glossary word: "dna" in "plochu dna kapsy" is the genitive singular of "dno" (floor).
- `site/content` cbf561c0cdd9eaae: "osu" is the accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 336cbcdfff6b7b99: "stůl rotační osy" already uses the glossary word "rotační osa" in the genitive; the checker missed the inflection.
- `site/content` 65644cb00d177faa: "osou" is the instrumental singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` fe035f5f322c6134: "stůl rotační osy" already uses the glossary word "rotační osa" in the genitive, and the tilting head stays separate; the checker missed the inflection.
- `site/content` 5454d1d121c85f09: Already uses the glossary words: "os" (genitive plural) and "osy" are inflections of "osa", and "rotační osy" is the plural of "rotační osa".
- `site/content` 8bb5c9a4cc6aa747: Already uses the glossary word: "rotačních os" is the genitive plural of "rotační osa".
- `site/content` fe72c392f3a966e6: Already uses the glossary term: "Rotační osy" is the plural of "rotační osa".
- `site/content` 395e907ea04d626e: Already uses the glossary term: "rotační osy" is the plural of "rotační osa".
- `site/content` ef9edc408c9582db: Already uses both glossary terms: "rotační osou" is the instrumental of "rotační osa" and contains "osa".
- `site/content` d3f5282af855597f: Already uses both glossary terms: "rotační osu" is the accusative of "rotační osa" and contains "osa"; "3osé" is a compound of "osa".
- `site/content` 0a8dd4679ada05b7: Already uses the glossary term: "Rotační osy" is the plural of "rotační osa".
- `site/content` d968e65b2412395a: Already uses the glossary term: "rotační osu" is the accusative of "rotační osa".
- `site/content` d1a9635b310bc524: Already uses the glossary term: "s rotační osou" is the instrumental of "rotační osa".
- `site/content` 2bbb6e56a2c9645f: Already uses the glossary term: "naklápěcí rotační osu" is the accusative of "rotační osa", and it also covers a tilting head.
- `site/content` b548ae6077af7f1d: Already uses both glossary terms: "rotační osy" is the genitive of "rotační osa", and "osu" is the accusative of "osa".
- `site/content` 7738f2fb9e8c6eaf: Already uses the glossary term: "této rotační osy" is the genitive of "rotační osa".
- `site/content` fda4ce7d8fff8c8b: Already uses the glossary term: "bez osy C" has the genitive of "osa".
- `site/content` d0ab420c2ab0b901: Already uses the glossary term: "na otáčející se ose A" has the locative of "osa".
- `site/content` b1aca6401410874a: Already uses the glossary term: "u rotační osy" is the genitive of "rotační osa".
- `site/content` 3a69f72c29ea8b60: Already uses both glossary terms: "rotační osou" and "rotační osy" are inflections of "rotační osa" and contain "osa".
- `site/content` 0fbfb73e1d8b398b: Already uses the glossary term: "rotační osy" is the genitive of "rotační osa".
- `site/content` 7bea6a60999a5114: Already uses the glossary term: "rotační osy" and "rotačních os" are genitives of "rotační osa".
- `site/content` 3ba37109c5c19716: Already uses the glossary word: genitive "rotační osy" in "řádky osy rotační osy" (rotary centerline rows).
- `site/content` 0ea6b84be867bef9: Already uses the glossary word: genitive "rotační osy" in "přímku rotační osy".
- `site/content` 2c33576908627e14: Already uses the glossary word: accusative "rotační osu"; it also covers the tilt-head.
- `site/content` 1832bfbded076f14: Already uses the glossary word: genitive "rotační osy" for the mounting face and the centreline.
- `site/content` dc59ff3b26603fb8: Already uses the glossary word: genitive "naklápěcí rotační osy".
- `site/content` 84852c1c36e7be81: Already uses the glossary word: genitive "rotační osy" in "Úhel rotační osy".
- `site/content` f7668b62c4b2b61d: Already uses the glossary word: instrumental "s rotační osou".
- `site/content` 774b08c85a47d757: Already uses the glossary word: locative "na rotační ose"; the other uses of Rotary are operation names that stay in English.
- `site/content` 938f6407e8fc1368: Already uses both glossary words: "osy", "osu", "osou" for axis and genitive "rotační osy" for rotary; Rotation axis is a field label.
- `site/content` dec22e4e9d193e48: Already uses the glossary word: genitive "rotační osy" in "při pohybu rotační osy".
- `site/content` cba8d54340cce746: Already uses the glossary word: genitive "rotační osy" in "rychlost rotační osy".
- `site/content` e8715134cae46277: Already uses the glossary word: genitive "rotační osy" in "spojité pohyby rotační osy".
- `site/content` 07f0ae624c14a94b: Already uses the glossary word: accusative "rotační osu".
- `site/content` 7dfbdcf9778363dd: Already uses the glossary word: instrumental "Operace s rotační osou".
- `site/content` 443466099c73d76d: Already uses both glossary words: locative "na rotační ose" for rotary and dative "k ose" for axis; Rotary Parallel is an operation name.
- `site/content` ac6d23b9b034e7d0: Already uses the glossary word: genitive "rotační osy" in "dvě otáčky rotační osy"; Rotary Offset is an operation name.
- `site/content` 3a7e4e6ed4261a7a: Already uses the glossary word: genitive "rotační osy" in "vektoru ⟦1⟧ rotační osy".
- `site/content` 19f88b14fb9a48c3: Already uses the glossary words, inflected: 'osou' and 'osu' (osa), and 'rotační osy' (rotační osa, genitive).
- `site/content` 4a211dffd50d9858: Already uses the glossary word: 'pro osy' is the accusative plural of osa.
- `site/content` 71f76d16046ada99: Already uses the glossary word: 'podél osy' is the genitive of osa.
- `site/content` 60aa002a65661d07: Already uses the glossary word: 'na osu A' is the accusative of osa.
- `site/content` 0f85c6ccae42480b: Already uses the glossary word: 'podél osy' is the genitive of osa.
- `site/content` ff38692d4ff530d3: Already uses the glossary term: 'na rotační osu' is the accusative of rotační osa.
- `site/content` ea89793c0a077b28: Already uses the glossary term: 'rotačních os' is the genitive plural of rotační osa.
- `site/content` 9688c2106c947dd9: Already uses the glossary term: 'rotační osu' is the accusative of rotační osa.
- `site/content` 62d13a39f2f37367: Already uses the glossary term: 'rotační osy' is the nominative plural of rotační osa.
- `site/content` 24ddbff6ee84d0ea: Already uses the glossary term: 's rotační osou' is the instrumental of rotační osa.
- `site/content` 4c100009bc3d02fb: Already uses the glossary term: 's rotační osou' and 'rotační osy' are inflections of rotační osa.
- `site/content` 3563a144edf01e0b: Already uses the glossary word: "rotačních os" is the genitive plural of "rotační osa".
- `site/content` 3d0eaece08e7ebad: Already uses the glossary words: "osy nástroje" is the genitive of "osa nástroje", and "podél této osy" is an inflection of "osa".
- `site/content` 403ddce7fb09f10e: Already uses the glossary word: "rotační osu" is the accusative of "rotační osa".
- `site/content` dd92410f91d7e322: Already uses the glossary word: "os" in "meze os" is the genitive plural of "osa".
- `site/content` dcfa88055519bf91: Already uses the glossary words: "každou osu" is the accusative of "osa", and "rotační osy" is the genitive of "rotační osa".
- `site/content` dd1ee5390d786c83: Already uses the glossary word: "každé rotační osy" is the genitive of "rotační osa".
- `site/content` 413aa0151f1c018f: Already uses the glossary word: "rotačních os" is the genitive plural of "rotační osa".
- `site/content` 6d279a86c6c5e5e4: Already uses the glossary word: "na dráze" is the locative of "dráha" (h changes to z).
- `site/content` b042c1f455d5312a: Already uses the glossary term, inflected: "rotačních os", "naklápěcí rotační osy", "rotační osu"; the checker missed the inflection.
- `site/content` 78f168bd4d0d17b9: Already uses the glossary term in the genitive singular: "rotační osy"; the checker missed the inflection.
- `site/content` f548c46639dcf723: Already uses the glossary term in the genitive plural: "pohyb rotačních os"; the checker missed the inflection.
- `site/content` 3be43381ac2e08ef: Already uses the glossary term in the genitive plural: "uspořádání rotačních os"; the checker missed the inflection.
- `site/content` 4b68ba432bf73d51: Already uses the glossary term in the genitive singular: "uvolnění rotační osy"; the checker missed the inflection.
- `site/content` a4708dca80daee16: Already uses the glossary term in the instrumental singular: "s rotační osou"; the checker missed the inflection.
- `site/content` da47fd129b1f3410: Already uses the glossary term in the instrumental singular: "osou nástroje"; the checker missed the inflection.
- `site/content` ec2d5c39758c15b9: Already uses the glossary term in the instrumental singular: "osou nástroje"; the checker missed the inflection.
- `site/content` 60f07d468292858f: Already uses the glossary word: 'rotační osou' is the instrumental of 'rotační osa'.
- `site/content` 106c18984a5e73ac: Already uses the glossary word: 'osy' is the genitive of 'osa'.
- `site/content` 2df73872f5279209: Already uses the glossary word: 'osy' is the genitive of 'osa'.
- `site/content` a7fc9215657f2e9a: Already uses the glossary word: 'podél osy' has the genitive of 'osa'.
- `site/content` b38a02a3cd2370f5: Already uses the glossary word: 'operace s rotační osou' has the instrumental of 'rotační osa'; the operation names stay in English.
- `site/content` 919ffc4c44ed7d14: Already uses the glossary word: 'rotační osou' is the instrumental of 'rotační osa'.
- `site/content` 7d87df8b8dc4158f: Already uses the glossary word: 'kolem osy otáčení' and 'kolem této osy' have the genitive of 'osa'.
- `site/content` 056d9637b3e5d0ab: Already uses the glossary word: 'operací s rotační osou' has the instrumental of 'rotační osa'; the operation names stay in English.
- `site/content` 9233efdb27bb5a26: Already uses the glossary word: 'operace s rotační osou' has the instrumental of 'rotační osa'; the operation name stays in English.
- `site/content` 0a154613a3e48db9: Already uses the glossary word: 'operací s rotační osou' has the instrumental of 'rotační osa'; the operation names stay in English.
- `site/content` c42ef6990eaf4884: Already uses the glossary word: 'operací s rotační osou' has the instrumental of 'rotační osa'; the operation names stay in English.
- `site/content` 0edc1b4ca2289c7c: Already uses the glossary word: 'osu' is the accusative of 'osa'.
- `site/content` 2f0947eca5f9e1ba: Already uses the glossary word: 'rotační osou' is the instrumental of 'rotační osa'.
- `site/content` 4b9ef038ae6199a5: Already uses the glossary word: 'polohách rotační osy' has the genitive of 'rotační osa'.
- `site/content` aa344b150a19814d: Already uses the glossary word: 'podél její proložené osy' has the genitive of 'osa'.
- `site/content` 71e24c46aabb5f14: "kolem osy tyče" already uses "osy", the genitive of the glossary word "osa"; the checker missed the inflection.
- `site/content` a307acfc8474bbed: "stock that the cutter leaves" is material left on the part after the cut (zbytkový materiál), not the raw block; "polotovar" would be the wrong sense. (other sense: stock)
- `site/content` e82081882628cefc: "kolem osy otáčení" already uses "osy", the genitive of the glossary word "osa"; the checker missed the inflection.
- `site/content` 8a5d83ac53ff7904: "Picked faces" are selected surfaces of the model (vybrané plochy); the glossary word "čelní frézování" is the facing operation, which is the wrong sense here. (other sense: face)
- `site/content` 38d2d90d68e10b83: "na své ose", "kolem osy tyče" and "kolem své osy" already use inflections of the glossary word "osa"; the checker missed them.
- `site/content` 8dd9a5b914592d0e: "podél proložené osy" already uses "osy", the genitive of the glossary word "osa"; the checker missed the inflection.
- `site/content` ab1f143fae8f2445: "poloha podél osy" already uses "osy", the genitive of the glossary word "osa"; the checker missed the inflection.
- `site/content` 30a9eac70e99ceb1: Already uses the glossary word: "rotační osy" (genitive of "rotační osa") in "ovinutí kolem rotační osy", twice.
- `site/content` e3b15c30ac57f2d6: Already uses the glossary word: "na rotační ose" (locative of "rotační osa").
- `site/content` a52f8daf69e44973: Already uses the glossary word: "kolem osy" (genitive of "osa").
- `site/content` a6fcc8701b5396a3: Already uses the glossary word: "nad osou" (instrumental of "osa").
- `site/content` 64a15f48719928af: Already uses the glossary word: "pro rotační osu" (accusative of "rotační osa").
- `site/content` a995d19a5102be60: Already uses the glossary word: "kolem osy rotace" (genitive of "osa"). Unrelated to the flag: "tedy vzor pro dokončování" repeats "dokončovací vzor" and is not in the English.
- `site/content` af51598d694ffbdf: Already uses the glossary word: "kolem osy" is the genitive singular of "osa"; the checker missed the inflection.
- `site/content` a4f837a478ef024a: Already uses the glossary word: "hrubování s rotační osou" is the instrumental singular of "rotační osa"; the checker missed the inflection.
- `site/content` c4c62f9c58f59895: Already uses both glossary words: "rotační osu" is the accusative of "rotační osa", and "úhel osy" is the genitive of "osa"; the checker missed the inflections.
- `site/content` d807fd4767e3158d: Already uses the glossary word: "osu rotace" and "kolem zadané osy" are inflections of "osa" that the checker missed.
- `site/content` e75477ffb53b3055: Already uses the glossary word: "na plynulé 4osé rotační ose" is the locative of "rotační osa".
- `site/content` 168fff8671a3b8b1: Already uses the glossary word: "podél osy" is the genitive of "osa".
- `site/content` 740ed85cd7160d98: Already uses the glossary word: "podél osy" is the genitive of "osa".
- `site/content` 80396506b33abb27: Already uses the glossary word: "podél osy" is the genitive of "osa".
- `site/content` 7e98847482455ec9: Already uses the glossary word: "podél osy" is the genitive of "osa"; the later "podél ní" refers back to it.
- `site/content` d1636c55e8d1231b: Already uses the glossary word: "podél osy" (twice) is the genitive of "osa".
- `site/content` 61f35e43254ed8c4: axis: the text already uses the glossary word, "z osy" (genitive of osa); the checker missed the inflection.
- `site/content` e2525274ecc70619: axis: already "podél osy" and "osu rotace" (inflections of osa). rotary: already "rotační osu" (accusative of rotační osa); elsewhere Rotary is part of the operation name Rotary Guided. lead: "tangential lead" is the lead-in move, correctly "tangenciální nájezd"; the glossary word stoupání means thr (other sense: lead)
- `site/content` 20d7a83c4e9b5baf: rotary: the text already uses the glossary term, "pojezdem rotační osy" (genitive of rotační osa); the checker missed the inflection.
- `site/content` c5be1d948e8d57e4: Already uses the glossary term: "rotační osou" is the instrumental of "rotační osa".
- `site/content` 50f072efb742d2ab: Already uses the glossary term: "osou nástroje" is the instrumental of "osa nástroje".
- `site/content` 9bcdafae32b08022: Already uses the glossary term: "rotačních os" is the genitive plural of "rotační osa".
- `site/content` e199c01b4cdd3eec: "Bore" is the name of the boring operation here, not a hole; "Vyvrtávání" is the correct Czech term, and "otvor" or "díra" would name the hole instead of the operation. (other sense: bore)
- `site/content` 11ea814649d84283: Already uses the glossary term: "rotační osou" is the instrumental of "rotační osa", in all five rotary operation names.
- `site/content` e5a8b2971b04e0b8: "Bore" is the name of the turning operation (boring) here, not a hole; "Vyvrtávání" is the correct Czech term, and "otvor" or "díra" would name the hole instead of the operation. (other sense: bore)
- `site/content` 0c359ef074ba9030: Already uses the glossary term: "rotační osou" is the instrumental of "rotační osa", in both rotary operation names.
- `site/content` f4e8602091184984: Already uses the glossary word: "osy nástroje" is the genitive singular of "osa nástroje"; the checker missed the inflection.
- `site/content` 4ebb8076181e1867: Already uses the glossary word: "dně" is the locative singular of "dno"; the checker missed the inflection.
- `site/content` e30c999bba5ccdc1: "Tool and cutting data" is the on-screen name of a parameter group in the app, so it stays in English like the other labels; neither term is used as running text here. (other sense: tool, cutting data)
- `site/content` a331496251762211: "poznámky k dráze" already uses "dráze", the dative singular of the glossary word "dráha" (h changes to z), which the checker missed.
- `site/content` deb17648913c7090: "2D Contour" is the name of the operation in the app and stays in English; the segment has no other use of contour. (other sense: contour)
- `site/content` 6d2ee1ad4f22751d: Already uses the glossary word: "plocha dna" has "dna", the genitive of "dno".
- `site/content` 1e4ec04b17f0c9ef: Already uses the glossary word: "poznámka k dráze" has "dráze", the dative of "dráha".
- `site/content` 9a5f48341df5dbda: Already uses the glossary word: "po dně" (twice) has "dně", the locative of "dno".
- `site/content` 3af4d4c240d2b924: Already uses the glossary word: "do dna kapsy" has "dna", the genitive of "dno".
- `site/content` a7f2a7cefda3027d: "path notes" is already "poznámky k dráze"; "dráze" is the dative singular of the glossary word "dráha" (h changes to z), which the checker missed.
- `site/content` a29eefaf937b65a0: "path notes" is already "Poznámky k dráze"; "dráze" is the dative singular of the glossary word "dráha" (h changes to z), which the checker missed.
- `site/content` d1a1782b5d4cd6c5: "a note on the path" is already "poznámka k dráze"; "dráze" is the dative singular of the glossary word "dráha" (h changes to z), which the checker missed.
- `site/content` d7e212cde0615013: "cuts" is a verb here (machines the wall), correctly "obrábí"; the glossary "řez" is the noun for one cutting action. (other sense: cut)
- `site/content` 53dd53c4f72af952: "na dráze" is the correct locative singular of the glossary word "dráha" (h changes to z); the checker missed the inflection.
- `site/content` 373eb99b1531d075: Plunge is here only the name of an option in the app's entry Type list (next to Helix, Ramp and Arc), so it stays in English; the verb 'plunges' occurs only inside the program message token. (other sense: plunge)
- `site/content` 17407a5cdc3dcf4c: Already uses the glossary word: 'dna' is the genitive singular of 'dno'.
- `site/content` 7db3d0cbad456b3f: Already uses the glossary word: 'dráze' in 'v poznámkách k dráze' is the dative singular of 'dráha'.
- `site/content` a218a15ff2eaa3d6: "Zero" is the value 0 of the Floor radius field (a flat floor), not the reference point the program measures from; "Nula" is right and "počátek" would be wrong. (other sense: zero)
- `site/content` 655ed7ec17bf9cc2: The text already uses the glossary word: "konec dna" has "dna", the genitive singular of "dno", which the checker missed.
- `site/content` 9679a8010bd4a479: "cut it as a plain Slot" is a verb in the imperative inside a program message; "vyřízněte" translates it correctly, and the noun "řez" does not fit. (other sense: cut)
- `site/content` f4d45a364f2af54d: "dně" is the locative singular of the glossary word "dno" (na dně = on the floor); the checker missed the inflection.
- `site/content` 7ac2780302120005: Already uses the glossary word: "na ose" is the locative of "osa"; the checker missed the inflection.
- `site/content` b28e777358247b65: Chamfer is the name of the operation here (Sketch Chamfer, Model Chamfer, next to Deburr), not the angled cut on the part; operation names stay in English. (other sense: chamfer)
- `site/content` f7dcbfba8e3cf529: "2D Chamfer" is the name of the operation, not the angled cut on the part; operation names stay in English. (other sense: chamfer)
- `site/content` ad4050ea69bd7f3e: Already uses the glossary word: "s rovným nebo klenutým dnem" has the instrumental of "dno"; the checker missed the inflection.
- `site/content` 2cb0e8bdcfef82f8: Already uses the glossary word "dno" for all three uses of "floor", in inflected forms the checker missed: "na dně" (twice, locative) and "části dna" (genitive).
- `site/content` af17fdcf1866cf0c: Already uses both glossary words, inflected: 'na dně' is the locative of 'dno' (floor), 'k dráze' is the dative of 'dráha' (path); the checker missed the stem changes.
- `site/content` fd7933ddaaad1f07: Already uses the glossary word, inflected: 'u své osy', 'osu díry' and 'od této osy' are forms of 'osa' (axis); the checker missed them.
- `site/content` d5a3c854d7cb1ad4: "Poznámky k dráze" already uses the glossary word: "dráze" is the dative singular of "dráha" (h changes to z), and the sense (toolpath) is right.
- `site/content` b4894a2e1d5c142a: "od osy nového začátku" already uses the glossary word: "osy" is the genitive singular of "osa", and the sense (reference line of the restart) is right.
- `site/content` 72c6b157eb5d8a7c: "ve směru osy nástroje" already uses the glossary term: "osy nástroje" is the genitive singular of "osa nástroje", and the sense is right.
- `site/content` f85df33819f96696: Already uses the glossary word 'osa': 'jedné osy' (genitive singular) and 'obou os' (genitive plural); the checker missed the inflections.
- `site/content` 099bca547b66a5cd: Already uses the glossary word 'dno': 'dna' is its nominative/accusative plural (floors); the checker missed the inflection.
- `site/content` f7917fff48a3dc54: "path" is already translated with the glossary word: "dráze" in "Poznámky k dráze" is the dative singular of "dráha" (h changes to z), which the checker missed.
- `site/content` 041c3e25b9b64c71: "surface" is already translated with the glossary word: "v ploše" is the locative singular of "plocha" (h/š consonant change), which the checker missed.
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire's product name "Berco Cut", which stays as it is; it is not a cutting action. (other sense: cut)
- `site/content` 37e2a3f938d702a5: "axis" is already translated with the glossary word: "os" in "podél žádné z obou os" is the genitive plural of "osa".
- `site/content` 0c9bf4c792aa867d: "path" is already translated with the glossary word: "dráze" in "na dráze" is the locative singular of "dráha".
- `site/content` 2e31c30b8993c825: "floor" is already translated with the glossary word: "dně" in "na dně" is the locative singular of "dno".
- `site/content` 37ef0f753da8d4fe: "axis" is already translated with the glossary word: "osu" in "osu Z" is the accusative singular of "osa".
- `site/content` d79e16f558b7d9f9: "nad dnem vyjiskření" already uses "dno" (instrumental singular "dnem") for the burn floor; the checker missed the inflection.
- `site/content` 4ee216b655c191de: "rovnoběžné s osou" already uses "osa" (instrumental singular "osou") for axis-aligned; the checker missed the inflection.
- `site/content` a3c48a342442abc3: "Základna dna dutiny" already uses "dno" (genitive singular "dna") for the cavity floor; the checker missed the inflection.
- `site/content` 7e20ec005ee97d2d: "Odstup hrotu ode dna" already uses "dno" (genitive singular "dna") for the floor stand; the checker missed the inflection.
- `site/content` d344f7cab09d5c8c: Already uses the glossary word: 'dna' is the genitive singular of 'dno' (základna dna tvarové dutiny).
- `site/content` c9a1f6b7b1e19ad8: Already uses the glossary word: 'dna' is the genitive singular of 'dno' (za základnu dna tvarové dutiny).
- `site/content` 38be9e9b51dd2b43: Already uses the glossary word: 'osy' is the genitive singular of 'osa' (podél jedné osy).
- `site/content` 6b3f339d8605929c: The text already uses the glossary word: "dráze" in "poznámky k dráze" and "Poznámka k dráze" is the dative of "dráha"; the checker missed the h/z stem change.
- `site/content` 78567176cf274d26: The whole segment is an open fragment of a message the program prints, so it stays in English; 'contour C...' is the printed operation label, not translatable prose. (other sense: contour)
- `site/content` 80521adc53e4c5c7: Already uses the glossary word: 'os X, Y i Z' and 'podél osy' are inflections of 'osa' that the checker missed.
- `site/content` 393f83b8f8b4d2a5: Already uses the glossary word: 'osu' is the accusative of 'osa', which the checker missed.
- `site/content` 89549f2872840243: Already uses the glossary word: 'svou osu', 'v jedné ose' and 'v každé snímané ose' are inflections of 'osa' that the checker missed.
- `site/content` cca35acc2f3c0ce4: Already uses the glossary word: "každé nalezené osy" is the genitive singular of "osa".
- `site/content` a6d7f8459be411b6: Already uses the glossary word: "v jedné ose" (locative) and "jednu nalezenou osu" (accusative) are inflections of "osa".
- `site/content` 0ea00ffd73c80e46: Already uses the glossary word: "nula osu vynechá" (accusative) and "podél osy X" (genitive) are inflections of "osa".
- `site/content` e9541d32a1b25af4: Axis: "s osou C" and "s osou Y" are the instrumental of "osa". Turning: "soustružnické centrum" is the standard Czech term for a turning centre, with the adjective from the same root as "soustružení".
- `site/content` 92f04de05b7c8275: Already uses the glossary word: "kolem jeho osy" and "kolem osy soustružení" are the genitive of "osa".
- `site/content` 5e0c664ecd958491: Already uses the glossary word: "na dráze nože" is the locative of "dráha" (h changes to z).
- `site/content` 5b139e02df4f3f47: Already uses the glossary word: "po celé dráze" is the locative of "dráha" (h changes to z).
- `site/content` c91c6ec75f1ffbf2: axis: the text already has 'k ose', the dative of the glossary word 'osa'; the checker missed the inflection.
- `site/content` 874b6c88353af466: All flagged terms stand only inside program messages in straight quotes, which stay in English by rule. face: also a verb there ('a point cannot face'), not the noun. (other sense: face)
- `site/content` 480bc88d36c2a633: stepdown, stock, roughing: they stand only inside program messages in straight quotes, which stay in English by rule; the sense is the glossary sense.
- `site/content` f53a6fa6f4efb6de: floor: the text already has 'na stěnách a dně', the locative of the glossary word 'dno'; the checker missed the inflection.
- `site/content` 33cf44bf810836a8: All flagged terms stand only inside program messages in straight quotes, which stay in English by rule. fit: a verb, 'have room' ('a groove cannot fit'), not a mechanical fit (uložení). cut: a verb ('cuts no band'), not the noun řez. (other sense: fit, cut)
- `site/content` 0052848801b1e5b9: axis: the text already has 'na osu', the accusative of the glossary word 'osa'; the checker missed the inflection.
- `site/content` c52e74bf06f6b4ec: All flagged terms stand only inside program messages in straight quotes, which stay in English by rule. air: the empty space past the top of the bar, not an air cut, so 'řez naprázdno' would be wrong. (other sense: air)
- `site/content` 96efb1dfdaf2e827: Already uses the glossary word: "na ose" (twice) is the locative of "osa"; the checker missed the inflection.
- `site/content` fd4ed86e9b255094: Already uses the glossary word: "na ose" is the locative of "osa"; the checker missed the inflection.
- `site/content` 1c2b0dca11f3a64f: Waterjet pierce: the jet erodes the hole and burns nothing, so "propálení" (plasma/laser burn-through) is the wrong process; "průstřel" is right. (other sense: pierce)
- `site/content` f14de8f3033ddf36: Waterjet pierce time, next to the abrasive delay: nothing is burned, so "propálení" (plasma/laser) is the wrong process; "průstřel" is right. (other sense: pierce)
- `site/content` df6efd1aa95beb28: Waterjet pierce: the jet erodes the hole and burns nothing, so "propálení" (plasma/laser) is the wrong process; "průstřel" is right. (other sense: pierce)
- `site/content` de860f3aac72b491: Waterjet pierce time: nothing is burned, so "propálení" (plasma/laser) is the wrong process; "doba průstřelu" is right. (other sense: pierce)
- `site/content` d818f5b115b9e2f9: "s osou C" already uses the glossary word: "osou" is the instrumental singular of "osa"; "5-axis" is part of the machine name and stays in English.
- `site/content` afffd6258e72640e: "podél osy nástroje" already uses the glossary term: "osy nástroje" is the genitive singular of "osa nástroje".
- `site/content` 3030189e569228b2: Already uses the glossary term: "rotační osy" is the accusative plural of "rotační osa".
- `site/content` d01bfe573e4c794b: Already uses the glossary terms: "rotační osy" and "rotační osu" are inflections of "rotační osa" and of "osa".
- `site/content` 9c4a3e6d94edfd71: Already uses the glossary terms: "rotační osu" is the accusative singular of "rotační osa" and contains "osa" inflected.
- `site/content` 36168f0b2f3cf2c8: Already uses the glossary term: "v ose nástroje" is the locative singular of "osa nástroje".
- `site/content` d838af5baea7c3ef: "znaménko osy" already uses the glossary word: "osy" is the genitive singular of "osa", which the checker missed.
- `site/content` d19402fb9ee4d5e9: "slova rotačních os" already uses the glossary term: "rotačních os" is the genitive plural of "rotační osa", which the checker missed.
- `site/content` fe0b3321e596a639: "pro měřené osy" already uses the glossary word: "osy" is the accusative plural of "osa"; AXIS is a literal keyword and stays in English.
- `site/content` fa8f220929606851: "slova rotačních os" already uses the glossary term: "rotačních os" is the genitive plural of "rotační osa", which the checker missed.
- `site/content` 45f342a3558d691b: Already uses the glossary word: "osy" is the genitive singular of "osa" ("písmeno osy" = axis letter); the checker missed the inflection.
- `site/content` fb99e07c77c4ff6b: Already uses the glossary word: "rotační osy" is the genitive singular of "rotační osa"; the checker missed the inflection.
- `site/content` 27e9479d90413f4d: Already uses the glossary word twice: "os" (genitive plural) and "osy" (genitive singular) of "osa"; the checker missed the inflections.
- `site/content` 34158fb33bbf6343: The text already uses the glossary word: "osu" is the accusative singular of "osa"; the checker missed the inflection.
- `site/content` 6cf7d0198fc8f57a: "Slot" is the name of the CamCraft operation here, not the groove itself, so it stays in English ("operace Slot"). (other sense: slot)
- `site/content` 0a21e171af4ab2fa: The text already uses the glossary word: "Na dně" is the locative singular of "dno"; the checker missed the inflection.
- `site/content` 8f72aa2e0656054f: Already uses the glossary term: "s rotační osou" is the instrumental singular of "rotační osa"; the checker missed the inflection.
- `site/content` 4bbc9bf2a18f2876: Already uses the glossary term: "podél osy pouzdra" has "osy", the genitive singular of "osa"; the checker missed the inflection.
- `site/content` d440b64c08abcd5c: Already uses the glossary term twice: "ve směru osy" (genitive) and "napříč osou" (instrumental) are inflections of "osa"; the checker missed them.
- `site/content` 98a87bc4de1d7350: Already uses the glossary term: "podél osy kořenového prvku" has "osy", the genitive singular of "osa"; the checker missed the inflection.
- `site/content` 2e56509d1f955622: The text already uses the glossary word: "osy" is the genitive singular of "osa" ("za konec osy" = past the end of the axis); the checker missed the inflection.
- `site/content` a5e3f24e35d80a3b: Already uses the glossary word: "osu" is the accusative singular of "osa" ("osu dílce", "osou Z" is the instrumental); the checker missed the inflection.
- `site/content` 4761a791a45ae56a: "rotary" is already translated with the glossary word: "práce s rotační osou" is the instrumental singular of "rotační osa".
- `site/content` 911364b45dc1a643: "Rotary axes" is already "Rotační osy", the nominative plural of the glossary word "rotační osa".
- `site/content` e46baf2ce6b85c7e: "rotary travels" is already "pojezdech rotačních os", the genitive plural of the glossary word "rotační osa".
- `site/content` f6ec5c8b6d1d9737: "rotary axis's" is already "rotační osy", the genitive singular of "rotační osa", which also contains the glossary word "osa" for "axis".
- `site/content` 4a988766ca1a88d1: The text already uses the glossary term 'rotační osa' in correct inflections the checker missed: 'na rotační ose' (locative) and 'střed otáčení rotační osy' (genitive).
- `site/content` 819b3de316c246da: "Stock" occurs only in "the Stock page", the name of an app page, which stays in English; the raw material itself is not mentioned. (other sense: stock)
- `site/content` 8a577ede2741db68: The text already uses the glossary word "osa" in correct inflections: "podle ploch, os" (genitive plural) and "cílovou osu" (accusative singular); the checker missed them.
- `site/content` 8813feb612becd0e: "pojezd os" already uses the glossary word: "os" is the genitive plural of "osa" (axis), which the checker missed.
- `site/content` 0f9aeae3aab19404: The text already uses the glossary word: "osy" in "pro výběr špičky nebo osy" is the genitive singular of "osa"; the checker missed the inflection.
- `site/content` edc6084822f90412: Already uses the glossary word: "Dva body na ose" has "ose", the locative singular of "osa", for "The two points on the axis"; the checker missed the inflection.
- `site/content` cb56936ecb42a1f2: Already uses the glossary word: "podél osy pouzdra" has "osy", the genitive singular of "osa", for "along the sleeve's axis"; the checker missed the inflection.
- `site/content` 44e732d11c331458: "axis" is already translated with the glossary word: "osu Z a osu X" is the accusative singular of "osa", which the checker missed.
- `site/content` ba804eca63f168f2: Already uses the glossary word osa: 'v ose C' (locative) and 'osy C' (genitive) are correct inflections that the checker missed.
- `site/content` 34f8e4167c66afed: Already uses the glossary word 'osa' in correct inflections: 'v ose C' (locative) and 'rychlost osy C' (genitive); the checker missed them.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 530 uses, 433 ok, 96 other sense, 1 violation.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7638 uses, 6677 ok, 944 other sense, 17 violations.

Before the merge of main on 2026-12-24 the check counted 15 and 277 violations. Main's list of Czech inflections
(`tools/docs-i18n/inflect.py`) now accepts the forms that it had missed. Each flag that is left has its reason above; the
reasons of the flags that are gone stay as a record.

## Time and tokens (without read 3 and read 4)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 452 | 3310374 | 3817839 | 1084641 | 24.47 | 99 |
| glossary | 85 | 340 | 492046 | 1139290 | 47831 | 5.12 | 11 |
| read1 | 102 | 408 | 2355536 | 3008652 | 155086 | 22.55 | 26 |
| read2 | 102 | 408 | 2279476 | 2995703 | 117964 | 21.20 | 21 |
| retry | 16 | 64 | 116366 | 243798 | 14234 | 0.63 | 2 |

Wall time: 2026-12-23 09:49 PST to 2026-12-23 10:47 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `8384d13d6b` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 203 segments that were
new or changed (201 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 42 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 203 segments | 0 / 7 / 4 / 7 |
| 3, 42 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 1 / 1 / 0 / 0 |

Class A:

- `413ecf4c`: 'plunges under it' could read as plunging under the part.

Class B:

- `54bd2f2c`: 'Z stop' read as a hardware stop, now end of travel; 'within about two cells without a visible cut' was garbled.
- `fa5dcdbb`: Leads covered only the lead-in, so checks and omissions seemed not to apply to lead-outs; subject and object of radial lift ambiguous.
- `413ecf4c`: 'C stamp' was a vague 'C setting'; it is the C value that the program states.
- `23b285a1`: Part that turns about Y or X read as set at an angle once; Lift link style had another term than elsewhere.
- `8aa7afdb`: Step that 'fits' (is allowed) read as physically fitting into the channel; 'finishing contour' garbled.
- `2aa76d08`: 'What is further off is held': did not say that the post is blocked or that the message gives the distance.
- `cf1c7fee`: 'its floor' pointed to the setup or stock instead of the vise.
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 532 uses, 435 ok, 96 other sense, 1 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7861 uses, 6867 ok, 975 other sense, 19 violations.
- Violations in the segments of this run: 3 ("turning" 2, "plunge" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/cs.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/cs.md`, and the user-guide pages were rebuilt from `485ba2026f`.

No correction came out of the meaning read; pages were rebuilt at `485ba2026f` and checked.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 537 uses, 439 ok, 97 declared another sense, 1 violations.

This is not a native review. Tokens and time were not recorded.
