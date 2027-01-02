<!-- provenance: report of the full docs translation run (xlate-nb-job); made by the driver, our own text. -->
# CamCraft docs in Norwegian Bokmål (nb): full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `43d50b41e4`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/nb` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/nb/user-guide` and `pilot/docs-full/nb/site` (`build --target labs`).
- Tag: the tool and the glossary name this language `no`, so the page folders inside `pilot/docs-full/nb/` are `no/`; the memory is `pilot/docs-full/memory/nb`.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages where it found a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3 (read 2: 5 class A in 5125 warning segments, 0.10 in 100). It was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 4 / 4 (8) | 0 / 3 (3) | 1 / 1 (1) | 1 / 3 |
| site/content | 4738 | 4738 | 0 | 39 / 94 (133) | 5 / 22 (27) | 17 / 44 (61) | 16 / 88 |

## Read 3

A third meaning read (2026-12-23) by fresh Claude Opus readers that had no part in the earlier steps. They were subagents of
the agent that ran the read, not separate `claude -p` runs: that command was not permitted in the session.

- **What was read:** a script listed each segment whose English has a warning, a prohibition or a refusal; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side (`climb`,
  `conventional`, `left`, `right`, `inside`, `outside`, `above`, `below`); a sign; a limit; a clamp, a jaw, a spindle, a
  rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3737 of the 5239 segments with words (345 of
  `docs/user-guide`, 3392 of `site/content`), in 47 parts of about 80, one reader for each part. Each reader had `rules.md`
  and a list of returning errors, and had to name the critical Norwegian words of every segment; a script checked that no
  segment was left out and that the words are in the text.
- **Test of the reader:** a script put 24 faults (a lost "ikke", before/after, above/below, must/can and so on) into copies of
  3 parts in which the readers had found nothing. New readers found 21 of 24 and named nothing else. Missed: "etter" for "før"
  in "inspect the log for personal information", "under" for "over" and a stray "ned" in two sentences where they change
  little. These faults are plainer than some real ones.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 18 | 45 | 62 |
| Same faults in other segments, found by a search after read 3 | 3 | 43 | 46 |
| Read 4 | 0 | 3 | 3 |

Each correction was compared with the English before it was applied; 6 got other words than the reader proposed, and one was
not taken (below). All went through `plan` and `apply`; none was refused.

- **A, clearance as a level:** the clearance height, plane or radius was `sikkerhetsavstand`, a distance (a gap). "Clearance Z",
  "clearance 25 above the stock top" and "a microlift above clearance" named the wrong kind of value. Now `sikkerhetshøyde`,
  `sikkerhetsplan`, `sikkerhetsradius`. 17 of the 18, and 2 of the search. The readers gave the same fault A in one segment and
  B in another; in the search it is A when the value itself was called a gap, and B when the text still said "the height for",
  "the plane for" or "the radius for" the gap. `sikkerhetsavstand` stays where the English means a gap.
- **A, capture of a punch:** "confirm the capture separately for each punch" was `registreringen`, an entry of data. Now
  `fangingen`, with the heading of that section. This also closes the page error of `docs/user-guide`.
- **A, found by the search only:** "Unknown retract height is null" was `er null`, which also says "is zero". Now `uten verdi`,
  with a note that it is not the number. The same in 3 more segments (B).
- **B:** a datum face as a face of the work zero; the flutes as chip grooves in a list of tool parts; the brake of a rotary axis
  as a clamp; a record as `post`, which is the post processor here; the native format as the original one; spot drilling as
  marking; holding tabs as pins; a stepover with the word of the lateral shift; single additions and wrong references.
- **Not taken:** `avgrensning` for the boundary roles of a theme. `begrensning` is the glossary word and is on all pages. One
  reader found that it reads as a restriction. A native reader decides.

**Refused segments.** The first version of this report counted 29 segments of `site/content` as still refused. None was open:
`check` gives 0 segments missing before and after these reads. The 29 are texts that `docs/user-guide` has too, so they
were stored with that part and not a second time.

## Read 4

Read 3 had more than 10 of class A, so new readers read the listed segments of the 13 pages with a class A fault again, and all
segments of other pages that had changed: 1370 segments in 17 parts. They found 0 of class A and 3 of class B: existing
destinations as existing dimensions, a lead as a lead-in only, and "not newly refused" as "not refused again". All 3 were
applied. These 3 new texts were not read again by another reader.

Not read a third time: the 1502 segments that the script did not list. This is not a native review.

## Names of operations, and an air cut (2026-12-26)

The review of #1153 asked for the English names of operations beside the Norwegian ones, as in the other languages. A search over all
segments, each hit compared with the English:

| | A | B | Applied |
|---|---:|---:|---:|
| Names of operations, tabs, strategies and options; an air cut | 30 | 182 | 212 |
| Last read of 220 changed segments by fresh readers | 0 | 3 | 3 |

- **Names:** an operation, a tab or a strategy stands in English, with the Norwegian word in brackets where it helps: *Drill (boring)*,
  *Bore (utboring)*. *Boring* alone was the name of Drill and reads as Bore in English (A where a person picks the operation by it).
- **An air cut:** *luft* alone, or a cut that is free, did not say that it is a proving run clear of the material. Now *prøvekjøring i luft*.
- **Not in the table:** 3 segments on the clamp clearance of a sheet job, which is a height; 5 on a clearance level or an air cut; and 5 cells
  with height fields (Clearance Z, Top Z, Bottom Z), whose names now stand in English as in the app.

Labels of settings (Slot width, Stepover and others) and general words for a process stay in Norwegian. The rules are in
`tools/docs-i18n/rules.d/nb.md`.

## Glossary flags kept, with the reason

- `docs/user-guide` 3573202677212b23: 'face' here is a bounded surface of the punch model (angled faces, face lines, outer face), correctly 'flate'; the glossary word 'planfresing' is the face milling operation, which is the wrong sense on a wire EDM page. (other sense: face)
- `docs/user-guide` a546f03ca0b7cfef: "joint branch" is the inverse-kinematics solution of the machine's axes, not a relation between components or a weld joint; "leddgrenen" with its explanation is right, "forbindelse" would be wrong. (other sense: joint)
- `docs/user-guide` c7fade81899dc8ed: "in the air above the part" is the place clear of the material, not an air cut as a kind of move; "i luften over delen" is correct and "ledig kutt" would be the wrong sense. (other sense: air)
- `site/content` c481c411aa2dc11f: Facing here is the milling recipe, listed with two-setup squaring, pockets and holes and apart from the lathe; 'planfresing' is correct, while the glossary word 'plandreiing' means facing on a lathe only. (other sense: facing)
- `site/content` c59d09d2ea3acb10: "Pocket floor" is the name of an operation in the job, quoted in the prompt; it must match the name in the app, so it stays in English. (other sense: pocket, floor)
- `site/content` 8a6281f3048d23e4: "verktøynumre" is the correct Bokmål indefinite plural of the glossary word "verktøynummer"; the checker missed the inflection.
- `site/content` 91c6df1ebf914a10: "cut" is a verb form here ("the moves cut at an A index other than 0"), correctly translated with the verb "skjærer"; the glossary noun "snitt" (one cutting action or the material removed) does not fit. (other sense: cut)
- `site/content` dc0e2395e017ec8a: "exit" is here the place where the hole opens into the air, not the tool leaving the material, so "utkjøring" would be wrong; "munner ut" says it correctly. (other sense: exit)
- `site/content` d1d44316ed9d936a: "Dreiesenter" is the standard Norwegian word for a turning center; "dreie-" is the compound form of "dreiing", same sense, which the checker missed.
- `site/content` 941e86fdad4aa957: "mills" is a verb here (a lathe that also mills), correctly translated "freser"; the other uses are the machine kind name Mill-turn. "fresemaskin" (milling machine) would be wrong, because the machine is a lathe. (other sense: mill)
- `site/content` edbd2b01c6add0bf: "flat datum" is the physical flat reference surface that facing cuts, so "referanseflate" is right; "nullpunkt" is a zero point and cannot be flat or be milled. (other sense: datum)
- `site/content` 4847215f5bc16294: "cuts" is a verb here (the finish pass cuts with a light load), translated "skjærer"; the glossary "snitt" is the noun for one cutting action. (other sense: cut)
- `site/content` 9238f380c699927c: 'air' occurs only in the option name 'Air test, spindle empty' and its header text: a run with an empty, stopped spindle, not a tool feeding through empty space, so 'ledig kutt' (air cut) would be wrong; 'cut' occurs only as the verb in the printed text 'NOTHING CUTS', correctly glossed 'ingenting s (other sense: air, cut)
- `site/content` 11d037372059b0e6: Every "offset" here is a work offset on the control (G54 to G59, G154), correctly "nullpunktsforflytning"; the glossary note limits "forskyvning" to the parallel shift of a curve or path. (other sense: offset)
- `site/content` d9bb6b8a02cd2485: "offset" here is the work offset that setups share, correctly "nullpunktsforflytning"; the glossary note limits "forskyvning" to the parallel shift of a curve or path. (other sense: offset)
- `site/content` 6e3f1fbb2d02eafb: "matebevegelsene" is the correct compound of "mating" for "feed moves"; the checker missed the stem "mate-". "matehastighet" would wrongly name the speed.
- `site/content` 679fda38b2b13ba8: "facing" here is the milling recipe, listed apart from turning, so "planfresing" is right; the glossary word "plandreiing" is facing on a lathe. (other sense: facing)
- `site/content` 0000632d7e136712: "four faces" are the four sides of the bar, not the facing operation, so "sider" is right and "planfresing" would be wrong. (other sense: face)
- `site/content` 0c4225d8e881e555: "air cut" here is a proving run of the whole program clear of the material, not a feed move through empty space inside a toolpath; "ledig kutt" (idle/vacant cut) would not tell the reader to do a test run, while "prøvekjøring i luft, uten kontakt med materialet" does. (other sense: air)
- `site/content` c39cab9d39277395: "This is air" names the empty space past the stock end (clear of material), not an air-cutting pass; "ledig kutt" would call it a cut, the known "in air" error, and "bare luft" says it correctly. (other sense: air)
- `site/content` cd3cb0f0470f79cd: "fresesnittene" (milling cuts) already uses the regular compound form (frese-) of the glossary word "fresing"; the checker missed it.
- `site/content` 0549d9af614034b6: "Pocket" is only the name of the operation in the app menu path (2D tab > Pocket), a bold app label that stays in English; the recess itself is "recess" in the English. (other sense: pocket)
- `site/content` d4a94764a7820726: "Contour" is only the name of the operation in the app menu path (2D tab > Contour), a bold app label that stays in English. (other sense: contour)
- `site/content` ee5b89d40b1538c0: "verktøynumrene" is the correct definite plural of the glossary word "verktøynummer" (nummer -> numrene drops the e); the checker missed the inflection.
- `site/content` 7ca2575eaa070f3a: "stock" here is the layer of material left on the part for the final pass, not the raw block, bar or plate; "emne" would say that the whole blank is left, so "materialet" is right. (other sense: stock)
- `site/content` 1173da20513b4e68: "Verktøynumre" is the correct indefinite plural of the glossary word "verktøynummer"; the checker missed the inflection.
- `site/content` b2fe61fa92c81757: "verktøynumrene" is the correct definite plural of the glossary word "verktøynummer"; the checker missed the inflection.
- `site/content` 4b181c4b8a913e65: 'takes the tilted-tool path' means the branch of the check logic for a tilted tool, not a toolpath; 'bane' would wrongly say that the tool follows another toolpath. (other sense: path)
- `site/content` 3a69f72c29ea8b60: 'cut stock' uses 'cut' as a participle (stock that has been machined), not one cutting action or the material it removes; 'bearbeidede emnet' is right and 'snitt' would be wrong. (other sense: cut)
- `site/content` f7ec273446bd0e96: 'joint angles' are the kinematic angles of the machine's rotary axes, not an assembly relation between components or a weld joint; 'leddvinkler' is the standard Norwegian term and 'forbindelse' would be wrong. (other sense: joint)
- `site/content` b4a062bbf398fc17: 'is cut as a circle' is the verb (skjæres), not the noun 'snitt'; 'entry point' is the place where the hole starts on the face, not the tool's lead-in move (innkjøring). (other sense: cut, entry)
- `site/content` 5219e3c6cc9315ce: 'joint angles' are the angles of the machine's rotary axes in the kinematic chain (leddvinkler), not an assembly relation or a weld joint (forbindelse). (other sense: joint)
- `site/content` 413aa0151f1c018f: 'joint state' is the solver's set of rotary axis angles in the kinematic chain (leddtilstand), not an assembly relation or a weld joint (forbindelse). (other sense: joint)
- `site/content` f89173813920858d: "in air" means clear of the material, after a retract; "ledig kutt" is an air cut (a feed move that removes nothing), which is the wrong sense here. (other sense: air)
- `site/content` a307acfc8474bbed: 'cut' is a verb here (a part that you want to cut), correctly 'frese'; the glossary 'snitt' is the noun for one cutting action. (other sense: cut)
- `site/content` 38d2d90d68e10b83: All flagged terms stand only inside quoted program messages and operation names, which must stay in English; the only translatable text is 'Vanlige avvisninger'. (other sense: axis, rotary, contour, stepdown, setup, stock, part, cut)
- `site/content` a0ff88bc70fec873: 'infeed' is the radial depth that each roughing level takes off the bar, not the pass-by-pass infeed of a thread or groove; 'tilførsel' reads as feed or supply, so 'radial innmating' stands. (other sense: infeed)
- `site/content` a4f837a478ef024a: "air" here is the empty space where earlier operations already removed the material, not a tool motion at feed; "ledig kutt" (an air cut) would be the wrong sense, "luft" is right. (other sense: air)
- `site/content` 0f859b1308eb6589: "feeds around the rest" is a verb (the spiral moves on at feed), not the feed rate noun of the glossary; the verb "mater" says exactly that. (other sense: feed)
- `site/content` 0d11a70f37a4c3f7: "joint positions" are the kinematic positions of the machine axes (ledd in Norwegian kinematics), not an assembly relation between components or a weld joint; "forbindelse" would be wrong here. (other sense: joint)
- `site/content` 9bcdafae32b08022: "A/B joint solver" is the inverse-kinematics solver for the A and B rotary axis positions (ledd), not an assembly relation between components or a weld joint; "forbindelse" would be wrong here. (other sense: joint)
- `site/content` 9b112e2358d46e30: "cuts" is a verb here (one operation cuts one chain), correctly "skjærer"; the glossary "snitt" is the noun. (other sense: cut)
- `site/content` 7d6d5495ea1cf367: This is face milling on a milling page; the glossary "plandreiing" is facing on a lathe, so "planfresing" is correct. (other sense: facing)
- `site/content` 9d81b41f816ec6ed: "cuts" is a verb here (a new Face cuts from the stock top down), correctly "skjærer"; the glossary "snitt" is the noun. (other sense: cut)
- `site/content` cf89279eb6659d4b: "faces" is already translated with "planfreser", the verb form of the glossary word "planfresing"; the checker missed the inflection.
- `site/content` 9c6ffc8dc0b0c80a: The facing rows and facing area belong to a face milling operation; the glossary "plandreiing" is facing on a lathe, so "planfresing" is correct. (other sense: facing)
- `site/content` e30c999bba5ccdc1: "Tool and cutting data" is the on-screen name of a group in the app, which stays in English; both flagged terms occur only in that name. (other sense: tool, cutting data)
- `site/content` 6be7d0dfbdc43b32: "2D Chamfer" is the name of an operation in the app, which stays in English; the segment does not mention a chamfer on the part. (other sense: chamfer)
- `site/content` a5883648d8468020: "in air" here means clear of the material, past the open ends; "ledig kutt" would wrongly say an air cut, a pass that removes nothing. The text says "ute i luften, klar av materialet", which is right. (other sense: air)
- `site/content` 0cabc366e99e122f: "cut" is only a verb here (the contour cuts, the bands cut, a band that cannot be cut); the glossary means the noun "snitt". The verb "skjærer/skjæres" is right. (other sense: cut)
- `site/content` a8e839f2453d2fba: 'cut' is only a verb here (the region that Generate will cut; containment that cuts from air), correctly 'skjære' / 'skjærer'; the glossary noun 'snitt' (one cutting action) does not fit. (other sense: cut)
- `site/content` 4141db0db4230a2e: 'is cut over' is a verb (the tool mills across the hole), correctly 'freses over', not the noun 'snitt'; 'a tool that fits the counterbore' is a verb about tool size, correctly 'passer i', not a mating-part fit 'pasning'. (other sense: cut, fit)
- `site/content` d7fb576ccdd97105: 'is cut past' and 'is cut' are passive verbs, correctly 'skjæres'; the glossary noun 'snitt' (one cutting action) does not fit. (other sense: cut)
- `site/content` f70452e0366b6437: "2D or 3D Pocket" is the name of the app operation, listed beside 2D Adaptive and with the option names Adaptive and Offset rings, so it stays in English; it does not mean the recess itself. (other sense: pocket)
- `site/content` b2688729327d177d: "in air" is the place clear of material, outside the stock edge, where the tool goes down; "ledig kutt" means an air cut (a pass that removes nothing), which is the known error. "i luften utenfor materialet" is correct. (other sense: air)
- `site/content` 12514f8ba73a089e: "through air or already-cut material" names the empty space that the link crosses, not an air cut; "ledig kutt" would be the wrong sense. "gjennom luft" is correct. (other sense: air)
- `site/content` 591e6811f41c6f24: "in air", "air entry", "air lead" and "air room" mean the space clear of the stock, not an air cut, so "ledig kutt" would be wrong. "feeds down" is a verb for the motion, not the feed rate noun; "mater ned" is the correct verb of the same root as "mating". (other sense: air, feed)
- `site/content` a218a15ff2eaa3d6: "clearance height" is a Z level the tool lifts to, correctly "sikkerhetshøyden"; "sikkerhetsavstand" is a gap or distance, not a level, so it would be the wrong word here. (other sense: clearance)
- `site/content` 59f4c74d03f99873: "feeds" is a verb here (the cutter moves sideways into and out of the slot at feed), correctly "mates"; the glossary nouns "matehastighet"/"mating" mean the feed rate. (other sense: feed)
- `site/content` b28e777358247b65: Chamfer is only the name of an operation here (sketch Chamfer, Model Chamfer), so it stays in English; the angled edge itself is not mentioned. (other sense: chamfer)
- `site/content` f7dcbfba8e3cf529: Chamfer is only part of the operation name 2D Chamfer here, so it stays in English. (other sense: chamfer)
- `site/content` ad4050ea69bd7f3e: 'cut in rings' is the verb (to machine), correctly 'skåret i ringer'; the glossary word 'snitt' is the noun. (other sense: cut)
- `site/content` 8b6368cce07d3222: 'is cut' and 'would cut it' are the verb, correctly 'skjæres' and 'skjære'; the glossary word 'snitt' is the noun. (other sense: cut)
- `site/content` 718381da37e1f5ff: "cut" is only a verb here (a level is cut, loops cannot cut, a wall is cut), translated with the verb "tas/ta"; the glossary "snitt" is the noun for one cutting action or the material removed. (other sense: cut)
- `site/content` d84df1c2958ef399: "cut" is a verb here (the planner could not cut the area), correctly "skjære"; the glossary noun "snitt" does not fit. (other sense: cut)
- `site/content` 72c6b157eb5d8a7c: "cut" is a verb both times: "cut to the machining region" means trimmed ("klippet"), and "is cut past its open edge" is "skjæres"; the noun "snitt" does not fit. (other sense: cut)
- `site/content` b30797e86b554c70: "Offset" occurs only in the app option name "Offset rings", which stays in English; "finishing" is already translated with "finbearbeider", the verb form of the glossary word "finbearbeiding", which the checker missed. (other sense: offset)
- `site/content` 615710fcae0dfe08: All flagged terms occur only inside straight-quoted messages that the program prints, which must stay in English; the only translatable text, 'Common refusals', is translated. The terms are listed in other_sense because they are quoted program text, not because their technical sense differs. (other sense: ball-nose, tool, end mill, pattern, cut, stepdown, surface, boundary, finishing, floor)
- `site/content` 041c3e25b9b64c71: 'cuts every straight stretch to size' uses cut as a verb; 'skjærer ... på mål' is the correct verb, while the glossary word 'snitt' is the noun for one cutting action. (other sense: cut)
- `site/content` eb83dd88f21d0d41: "cuts" is a verb here (the simulation removes stock with the electrode's face); the glossary "snitt" is the noun for one cutting action, and a sinker electrode makes no snitt. (other sense: cut)
- `site/content` a3c48a342442abc3: The datum here is a reference height at the cavity floor; "nullpunkt" would read as the work zero (Z0), which is the wrong technical sense. (other sense: datum)
- `site/content` e607200b916796cb: The datum is the selectable reference the depth is read from (work top, cavity floor or approach plane), not a zero point; "nullpunkt" would read as the work zero. (other sense: datum)
- `site/content` 31e22f2917174dc3: The datum is the depth reference and the cavity floor reference height, not a zero point; "nullpunkt" would read as the work zero. (other sense: datum)
- `site/content` d344f7cab09d5c8c: The cavity floor datum is a Z reference level for the cavity bottom, not a zero point; 'nullpunkt' would read as the work zero, so 'referansenivået' stands. (other sense: datum)
- `site/content` c9a1f6b7b1e19ad8: The datum here is the Z level of the cavity floor (at Z ...); 'senk nullpunktet' would tell the reader to move the work zero, so 'referansenivået' stands. (other sense: datum)
- `site/content` e831bc0d3caf817a: "is cut" is a verb here (the torch cuts the corner at Corner feed), correctly "skjæres"; the glossary "snitt" is the noun for one cut. (other sense: cut)
- `site/content` 78567176cf274d26: The whole segment is a quoted message that the program prints, so it stays in English; contour and part have their normal sense but are not translated in printed text.
- `site/content` 0a1be068cc703068: The link text is the literal catalog folder path turning/contour-finishes, the same as in the URL, so it stays in English. (other sense: turning, contour)
- `site/content` e1b2b7ec9002df32: Lathe page: 'face' is the flat end surface of the part (planflate/flaten) and 'facing' is plandreiing; the glossary word planfresing means face milling and would be wrong here. (other sense: face)
- `site/content` 171dfd842f281b3f: The link text is the literal catalog folder path turning/taper-finish, the same as in the URL, so it stays in English. (other sense: turning, taper)
- `site/content` 443c3faebffcbfba: The link text is the literal catalog folder path turning/bushing, the same as in the URL, so it stays in English. (other sense: turning)
- `site/content` c66c95d7cfbb422f: 'bore' is a verb here and the text already uses the verb form of the glossary word, 'bore ut' (boring/utboring), which the checker missed; it also keeps boring apart from drilling ('å bore').
- `site/content` 6d3e8c2bae565e78: "boundaries" here are the start and end of the thread cycle in the post output, not a limit curve that restricts a toolpath; "begrensning" would read as a restriction of the cycle. (other sense: boundary)
- `site/content` a947826d68920464: "air-test program" is a test run of the whole program clear of material (option airTest), not an air cut, i.e. a feed move that removes nothing; "ledig kutt" would give the wrong sense, and "testkjøring i luften" says it correctly. (other sense: air)
- `site/content` 18c5a3af845be88c: "clearance height" is a Z level that is raised to a Z value; "sikkerhetshøyde" is the correct term, while "sikkerhetsavstand" is a distance (gap) and would be wrong for a Z position. (other sense: clearance)
- `site/content` 96851b95f1cc5800: "Facing the stock down" here is face milling on a milling setup (Heights tab, clearance plane, stock top); the glossary word "plandreiing" means facing on a lathe and would be wrong, "planfresing" is the correct term. (other sense: facing)
- `site/content` 9abf686be04563b5: 'stock' occurs only in app labels that stay in English: the checkbox **Set stock and WCS now** and the name of the Stock page; the running text says 'block', translated as 'blokk'. (other sense: stock)
- `site/content` 9c2251283e5712a8: Already uses the glossary word: "verktøynumre" is the correct indefinite plural of "verktøynummer"; the checker missed the inflection.
- `site/content` b604ab5ca5c5dbeb: Already uses the glossary word: "verktøynumrene" is the correct definite plural of "verktøynummer"; the checker missed the inflection.
- `site/content` b2437dc0a686bd92: Already uses the glossary word: "verktøynumrene" is the correct definite plural of "verktøynummer"; the checker missed the inflection.
- `site/content` ddd1a197cbbc5645: "the turning work" is the workpiece being rotated about X by an indexing 4th axis, not lathe work, so "dreiing" would be the wrong sense; "det roterende emnet" is correct. (other sense: turning)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 508 uses, 434 ok, 72 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7417 uses, 6349 ok, 990 other sense, 78 violations.

These are the numbers after the corrections of 2026-12-26. The list of flags above is from the run. The flags that came with
the corrections were not judged one by one; part of them are names of the app that now stand in English.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 442 | 3322715 | 3790211 | 1022978 | 23.90 | 106 |
| glossary | 56 | 224 | 352325 | 774789 | 35168 | 3.68 | 6 |
| read1 | 102 | 408 | 2433611 | 3079030 | 170250 | 23.49 | 28 |
| read2 | 102 | 410 | 2355371 | 3086415 | 126155 | 21.98 | 20 |
| retry | 13 | 52 | 97780 | 204593 | 8146 | 0.49 | 3 |

Read 3, its test and read 4 are not in the table: for subagents only the total is known. Read 3: 47 calls, about 2.69 million tokens, 41 agent minutes. Test of the reader: 3 calls, about 0.15 million tokens, 2 agent minutes. Read 4: 17 calls, about 0.99 million tokens, 14 agent minutes.

Wall time without read 3 and read 4: 2026-12-23 11:54 PST to 2026-12-23 12:58 PST. List price is what the tokens would cost on the API; the run used a subscription.

## State when these pages came to main (2026-12-26)

Compared with NeoTech/Camcraft `6656284c99`: the English of 25 of the 75 pages has changed since this translation, and
these pages still say what the older English said. The other 50 are up to date. Nothing was translated again. Each page of
the site names the CamCraft commit that it was translated from; the site has no other mark for a page that is behind.

| Page | Segments whose English changed or is new |
|---|---:|
| `site/content/developers/crates.md` | 1 |
| `site/content/guide/automate/cli.md` | 15 |
| `site/content/guide/automate/mcp.md` | 5 |
| `site/content/guide/check-and-post/machines.md` | 5 |
| `site/content/guide/check-and-post/posting.md` | 14 |
| `site/content/guide/fundamentals/post-and-machine.md` | 1 |
| `site/content/guide/getting-started/first-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-continuous-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-run.md` | 23 |
| `site/content/guide/getting-started/keyboard-and-mouse.md` | 2 |
| `site/content/guide/getting-started/workflows.md` | 10 |
| `site/content/guide/multi-axis/operations-multiaxis.md` | 24 |
| `site/content/guide/operations/_index.md` | 3 |
| `site/content/guide/operations/operations-2d.md` | 14 |
| `site/content/guide/operations/operations-3d.md` | 13 |
| `site/content/guide/operations/operations-probing.md` | 1 |
| `site/content/guide/operations/operations-turning.md` | 1 |
| `site/content/guide/reference/glossary.md` | 1 |
| `site/content/guide/reference/units-and-coordinates.md` | 1 |
| `site/content/guide/reference/windows-troubleshooting.md` | 2 |
| `site/content/guide/set-up/setups.md` | 3 |
| `site/content/guide/set-up/tools.md` | 12 |
| `site/content/guide/set-up/workholding.md` | 25 |
| `docs/user-guide/start-options.md` | 1 |
| `docs/user-guide/vendor-fixtures.md` | 1 |

## Second run (2026-12-28)

CamCraft's pages changed between `43d50b41e4` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 197 segments that were
new or changed (195 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 42 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 197 segments | 0 / 5 / 2 / 6 |
| 3, 42 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 0 / 2 / 0 / 6 |

Class B:

- `8cc602e6`: 'The heights stay the radial part' read as heights being the radial workpiece; they still mean the radial distance only.
- `f9e704d4`: a move is divided into shorter pieces; 'snitt' said shorter cuts.
- `49a91850`: pitch and lead were both 'stigning', so the two defaults were unclear; hole exit was the tool's 'utkjøring'.
- `3912b007`: the instruction 'start with this option' had become 'you can start'.
- `5fe489ae`: 'feltmotoren' reads as an electric motor; it is the height-field simulation.
- `413ecf4c`: "plunges under it" read as plunging under the part ("delen ... under den"); the tool plunges to the part in the leaned pose.
- `2aa76d08`: did not say that the post is held.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 510 uses, 436 ok, 72 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7625 uses, 6511 ok, 1033 other sense, 81 violations.
- Violations in the segments of this run: 4 ("clearance" 2, "tool number" 1, "path" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: "First run" has different link texts. *Fjærpassering* (spring pass), *målelengde* (gauge length).

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/nb.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/nb.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "hver bogen" (German leak) -> "hver bue" ("each arc").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 515 uses, 440 ok, 73 declared another sense, 2 violations.

This is not a native review. Tokens and time were not recorded.
