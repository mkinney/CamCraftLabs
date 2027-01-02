<!-- provenance: report of the full docs translation run (xlate-da-job); made by the driver, our own text. -->
# CamCraft docs in Danish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `43d50b41e4`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/da` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/da/user-guide` and `pilot/docs-full/da/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3 and read 4: a third and a fourth meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" and "Read 4"). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 3 / 10 (13) | 0 / 3 (3) | 18 / 2 (20) | 2 / 6 |
| site/content | 4738 | 4738 | 0 | 49 / 83 (132) | 12 / 30 (42) | 73 / 53 (126) | 12 / 118 |

"Still refused" was 29 in the first version of this report. That count was old: at the same source commit `status` gives 0
segments to translate and `build` leaves 0 in English. The refused ones had been answered later in the run.

## Read 3

A third meaning read (2026-12-23) by fresh Claude Opus readers (subagents, at most 5 at a time) that had no part in the
earlier steps.

- **What was read:** a script listed each segment whose English has a warning or a prohibition, `only`, `not`, `never`,
  `must`, an order word, a step, an axis, a direction, a side, a sign, a limit, a clamp, a spindle, a collision and the
  like. That is 3592 of the 5239 segments with words (320 user guide, 3272 site), in 45 parts of about 80, one reader for
  each part. Every segment is in the log of its reader.
- **Test of the reader:** a script put 28 faults (a lost "ikke", before/after, above/below, at least/at most and so on)
  into a copy of 81 of these segments. A fresh reader found 26 and named nothing else. Missed: one "skal" changed to
  "kan", and one lost "kun" that the English does not have as a word of its own.
- **Not fully independent:** one of the 45 readers saw a line of the Ukrainian report about the same fault in one segment.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 13 | 22 | 33 |
| Same faults in other segments, found by a search, and the 2 page errors | 17 | 32 | 49 |
| Read 4 | 0 | 0 | 0 |
| After read 4: work zero, peck, program section (see below) | 62 | 5 | 67 |

The readers called 5 of their findings class A. Counted evenly (the same fault gets the same class) it is 13. Each
correction was compared with the English before it was applied, and 11 got other words than the reader proposed. All went
through `plan` and `apply`: 0 refusals. Three segments were changed twice, so 146 different segments have a new text.

- **A, clearance height as a gap:** *sikkerhedsafstand* is a distance. Where the English means the height that the tool
  goes to, the pages now say *sikker højde*, and on the lathe *sikkerhedsplan*.
- **A, work zero as the machine's reference point:** *referencepunkt* is the point that the machine homes to. The origin
  of the WCS, of a plane, of the stock or of the model is now *nulpunkt*. The G28 return keeps *referencepunkt*.
- **A, one segment each, some with a repeat:** all tool offsets narrowed to the length offset; a captured punch as a
  registered one; a negative floor stock; a rapid override as a reduction.
- **B:** Bore as drilling (now *udboring*); a program record as a post processor (now *record*); peck drilling as
  *universal-dybdeboring*, the name of one control cycle (now *dybdeboring i trin*); a datum level as a line; holding tabs
  as *tapper*; an "only" with the wrong word; a program section as a section of a text (now *sektion*).
- **Not taken:** *begrænsning* for a boundary, in two segments. It is the glossary word from a control manual and is used on
  many pages. It can also be read as a restriction. A native reader decides.

## Read 4

Read 3 had more than 10 of class A. So fresh readers read the selected segments of the 14 pages with a class A fault again,
and all segments that had changed: 1295 segments in 16 parts. They found 0 of class A and 0 of class B.

The brief of read 4 told the readers to accept *referencepunkt* for an origin. That was wrong: one reader of read 3 and the
review of the pull request both named it. So it was corrected after read 4, in 62 segments, with 3 peck segments. One more
fresh reader read these 65 and found nothing. The last 2 segments (*sektion*) had no reader after the change.

## Still open for a native reader

- "Gouge" has several Danish words (*overskæring*, *utilsigtet indskæring*, *indhug*, *fejlsnit*). The glossary has no word
  from a book.
- *Spor* for a flute, *føringsvinkel* and *fremadvipning* for the lead angle, *formværktøjshulrum* for a cavity, *sluse* for
  the gate before the post, and *maskindel* for the workpiece.
- Some operation names are in Danish with no English name beside them.
- 1647 segments that the script did not list had no third read. This is not a native review.

## Glossary flags kept, with the reason

- `docs/user-guide` 5ae587d257605dcb: "Wire Contour" is the name of the app operation whose condition field is meant, so it stays in English; the segment has no other "contour". (other sense: contour)
- `docs/user-guide` a464299f676f1561: "Wire Contour" is the name of the app operation whose condition field is meant, so it stays in English; the segment has no other "contour". (other sense: contour)
- `docs/user-guide` 51cacb1080e91381: "Installed XY datum" is the work zero set on the machine, so "XY-nulpunkt" is right; "referencelinje" (a reference line) would be the wrong sense. (other sense: datum)
- `docs/user-guide` acdaeec2ba69569c: The glossary word means only the tool length offset; here 'work offset' is the zero point shift (nulpunktforskydning) and 'tool offset' is any tool correction, including diameter (værktøjskorrektur), so the length word would wrongly narrow the statement. (other sense: offset)
- `docs/user-guide` ffcc46321f6f9b78: The triads mark the zero points of coordinate systems, which is 'nulpunkt' in Danish; 'referencepunkt' is the CNC word for the machine's reference (home) point, so the glossary word has the wrong technical sense here. (other sense: origin)
- `docs/user-guide` c9877f05b22cc307: The machined part is the workpiece shown in the view, correctly 'den bearbejdede del'; 'maskindel' reads as a component of a machine, which this app shows as a separate thing, so the glossary word has the wrong sense here. (other sense: part)
- `site/content` 6e690c8d05bc0a7e: part: the glossary word 'maskindel' means a component of a machine; in this list, next to 'maskinen', it would read as the machine's own parts, not the workpiece being made. 'delen' is correct and clear. (other sense: part)
- `site/content` 574458eb5fb0fcb9: "gitre" is the correct indefinite plural of the glossary word "gitter" (the e drops); the checker missed the inflection.
- `site/content` 461431e0e036c1fc: "Gitre" and "gitre" are the correct indefinite plural of the glossary word "gitter" (the e drops); the checker missed the inflection.
- `site/content` 8a6281f3048d23e4: The text already uses the glossary word: "værktøjsnumre" is the correct indefinite plural of "værktøjsnummer"; the checker missed the inflection.
- `site/content` fa958180d24fa016: "clamp" here is a machine clamp switched by an M code (M10/M11); "spændejern" is a strap clamp tightened by hand, which no M code operates, so "M-kodestyret fastspænding" stands. (other sense: clamp)
- `site/content` 91c6df1ebf914a10: Here 'part' is the workpiece clamped on the A axis, still being cut from stock, and its coordinate frame, not a finished piece; 'emnet' is the correct shop word. 'Maskindelen' beside 'maskinen har en A-akse' and 'maskinmodellen' would read as a component of the machine that the A axis turns. (other sense: part)
- `site/content` dc0e2395e017ec8a: "exit" here is the open end of the hole, which comes out in the air instead of at a floor; "udkørsel" is the tool leaving the material, so it would be wrong here. (other sense: exit)
- `site/content` db06a443fae43de9: "work datum" here is the work zero of the project, a point; "referencelinje" is a reference line on a part, so it would be wrong here. "emnenulpunkt" (work zero) is right. (other sense: datum)
- `site/content` 96a3ea15735d816b: The origin here is the 0,0 point of the part coordinates, which is 'nulpunkt' in Danish; 'referencepunkt' is the machine reference (homing) point in CNC use, or any chosen reference point, so it could give a wrong turning centre. (other sense: origin)
- `site/content` ed174b82b5145d2a: The origin here is the zero point of the coordinate system, which the text states as 'koordinatsystemets nulpunkt'; 'referencepunkt' is the machine reference (homing) point in CNC use, so it would put the stock at the wrong place. (other sense: origin)
- `site/content` b4e94f70b0ac68b0: part: here it is the workpiece that the C table turns, which is "emnet" in Danish; "maskindel" on this page about machine axes would read as a component of the machine itself, so the glossary word has the wrong sense. (other sense: part)
- `site/content` b8430a97b7961e4e: The M92 Z datum is a machine coordinate zero (a Z position), not a reference line or datum feature on a part; 'referencelinje' would be wrong, 'nulpunkt' is right. (other sense: datum)
- `site/content` ab0483f88f0c5313: Already uses the glossary words: 'værktøjsnumre' is the regular plural of 'værktøjsnummer', and 'fræsetilspænding' is the normal compound form of 'fræsning' for milling feed.
- `site/content` 15c4a1fabf3497d7: 'Setups' is the name of an app page here, so it stays in English; the text does not speak of a clamping. (other sense: setup)
- `site/content` 205845ad39e6503e: "Drill" is the name of the app's operation here, so it stays in English ("Drill-operation"); "bor" would name the cutting tool. (other sense: drill)
- `site/content` 27a854cb8f7fbf4d: "before you cut" is the verb, correctly "før du skærer"; the glossary word "snit" is the noun for one cut. (other sense: cut)
- `site/content` edbd2b01c6add0bf: The datum here is a flat milled face; glossary 'referencelinje' means a reference line, which is the wrong geometry. 'plan referenceflade' is correct. (other sense: datum)
- `site/content` 6af3e681a9b8eb9f: 'Datum face' is a surface that locates the part; glossary 'referencelinje' means a reference line, which is the wrong geometry. 'referenceflade' is correct. (other sense: datum)
- `site/content` 4b9e69583c095ae9: "højtrykskølemidlet" is already the glossary word: a compound with "kølemidlet", the regular definite singular of "kølemiddel" (the stem contracts), which the checker missed.
- `site/content` 604604e065dcc015: datum: here it is the trunnion pivot position and the work offset point, not a line, so 'referencelinje' (reference line) is the wrong sense and 'reference' stands. origin: here it is the zero point of the work offset and of the world coordinate system; 'referencepunkt' on a CNC machine reads as the (other sense: datum, origin)
- `site/content` 27c815ccd2ee916d: "universal-dybdeboring" is the control's name for one cycle, universal pecking (205). Here "peck" describes G200 drilling with a peck, so that word would name the wrong cycle; "trinvis boring" says what is meant. (other sense: peck)
- `site/content` ddbe3116657b9a0b: "datum" is the work zero that cycle 247 sets, not a reference line on the part, so "nulpunkt" is right and "referencelinje" is wrong. "Peck holes" are holes drilled in steps and posted as plain moves; "universal-dybdeboring" names the control cycle 205, which the post does not write here. (other sense: datum, peck)
- `site/content` 88a0e8095d082f96: "plunges" are straight Z moves down on a three-axis mill; "indstikning" is mainly read as grooving or plunge-cutting, a machining method, so "lodrette nedføringer" is the right sense. (other sense: plunge)
- `site/content` fee08868596de756: peck: 'universal-dybdeboring' is the name of one specific control cycle (Heidenhain universal pecking), too narrow for peck drilling in general or for a single peck; 'Dybdeboring i trin' and 'boretrinene' are right. coolant: 'kølemidlet' is the definite form of the glossary word 'kølemiddel', which  (other sense: peck)
- `site/content` dcba215915e4322c: peck: 'universal-dybdeboring' is the name of one specific control cycle (Heidenhain universal pecking), wrong for the app's general peck drilling with chip-break and full-retract options and for the single pecks; 'Dybdeboring i trin' and 'boretrinene' are right, and **Peck** / **Deep peck (full retr (other sense: peck)
- `site/content` 50c16d152fd7da85: "cut" is only a verb here ("without cutting the part", "must cut it"), not the noun for one cutting action; "skære i" and "fjerne" say this correctly. (other sense: cut)
- `site/content` cc942d8b7b79fb31: The datum here is a bored hole or a machined face; "referencelinje" means a reference line, which is the wrong sense, and "fælles reference" is correct. (other sense: datum)
- `site/content` 516d403e881176d7: "stock setup" is the act of setting up (defining) the stock as the first step of the job, not one clamping with its operations; "opsætning af råemnet" says this, and "opspænding" would narrow it to clamping the workpiece. (other sense: setup)
- `site/content` 596c2903ef5b1a9e: "cuts" is a verb here ("skærer") and "uncut" is an adjective ("uskårne"); the glossary noun "snit" means one cutting action or the material removed. (other sense: cut)
- `site/content` 0549d9af614034b6: "Pocket" occurs only as the app's operation name in the menu path "2D tab > Pocket", which stays in English; the English calls the feature itself a "recess" ("fordybning"). (other sense: pocket)
- `site/content` d4a94764a7820726: "Contour" occurs only as the app's operation name in the menu path "2D tab > Contour", which stays in English. (other sense: contour)
- `site/content` ee5b89d40b1538c0: 'værktøjsnumre' is the correct indefinite plural of the glossary word 'værktøjsnummer'; the checker missed the inflection.
- `site/content` 7269d179f362709b: The text already uses the glossary word: "værktøjsnumre" is the regular indefinite plural of "værktøjsnummer" (nummer -> numre), which the checker missed.
- `site/content` 1173da20513b4e68: Already uses the glossary word: 'Værktøjsnumre' is the regular indefinite plural of 'værktøjsnummer' (nummer -> numre), which the checker missed.
- `site/content` b2fe61fa92c81757: Already uses the glossary word: 'værktøjsnumre' is the regular indefinite plural of 'værktøjsnummer' (nummer -> numre), which the checker missed.
- `site/content` 7dfbdcf9778363dd: "allowance" here is the deviation the radial field check permits, which a coarse mesh uses up; it is not material left on a surface for a later operation, so "overmål" would be the wrong sense and "tilladte afvigelse" stands. (other sense: allowance)
- `site/content` 71760ffbbecf36f5: 'part alignment' is the app's alignment of the workpiece in the setup, so 'justering af emnet' is right; 'maskindel' means a component of a machine and would read as aligning a machine component. (other sense: part)
- `site/content` d23aee13c7a30faa: The part here is the clamped workpiece that the shank and holder must clear, in Danish 'emnet'; 'maskindel' would read as a component of the machine, which is a different collision check. (other sense: part)
- `site/content` f00a860c7febeef1: 'part alignment' is the setup option that turns the workpiece, so 'justeringen ... af emnet' is right; 'maskindel' would read as aligning a component of the machine. (other sense: part)
- `site/content` ada6d15f27aee4e7: The part here is the workpiece mounted on the rotary, in Danish 'emnet'; in a text about machine layout 'maskindel' would read as a component of the machine that sits on the rotary. (other sense: part)
- `site/content` 680aa2dfce9b3217: The part here is the workpiece that stays still while the head moves, in Danish 'emnet'; 'maskindel' would read as a component of the machine that stays still. (other sense: part)
- `site/content` 646bb1dd6b5c1727: part: in this collision text 'maskindel' would read as a component of the machine itself, but the shank touches the workpiece, so 'emnet' is right. path: it occurs only inside the quoted program message, which stays in English; it has no other sense. (other sense: part)
- `site/content` 83a40d10c8769246: tool: it occurs only inside the quoted program message "move ... tilts the tool", which stays in English; it has no other sense, and the Danish prose has no tool to translate.
- `site/content` 49e61d47723399d8: "is cut" is a passive verb here, correctly translated with the verb "skæres"; the glossary "snit" is the noun for one cutting action, and "passes" is already "gennemløb". (other sense: cut)
- `site/content` d1636c55e8d1231b: The origin here is the zero point of the work offset, which is 'nulpunkt' in Danish; 'referencepunkt' in CNC Danish is the machine reference (home) point, so the from/to values would be read from the wrong place. (other sense: origin)
- `site/content` 4a8f1ab46b07f0b2: "lead" is the tangential lead-in/lead-out move (til- og frakørsel); "stigning" is only the thread lead (axial advance per revolution) and would be wrong here. (other sense: lead)
- `site/content` 42a350d7ea0a95aa: "lead" is the lead-in/lead-out move (til- og frakørsel), not the thread lead "stigning"; "flute" is the fluted cutting section of the tool with its own diameter and flat end (skærdelen), not the groove "spor". (other sense: lead, flute)
- `site/content` 277ca1ed83c88fc8: "lead" is the tangential lead-in/lead-out move (til- og frakørsel); "stigning" is only the thread lead and would be wrong here. (other sense: lead)
- `site/content` e2525274ecc70619: "tangential lead" in the quoted message is the lead-in/lead-out move (til- og frakørsel); "stigning" is only the thread lead and would be wrong here. (other sense: lead)
- `site/content` e832227be6ff7c79: Here the flank is the side face of the cone that touches the edge break; 'frigangsflade' is the clearance face behind a cutting edge, so 'sideflade' is right. (other sense: flank)
- `site/content` 0c359ef074ba9030: The datum picks are a flat face, an edge chain and a vertex or bore; 'referencelinje' means a reference line only, so 'referenceelementer' is right. (other sense: datum)
- `site/content` c7a9ff00ae0db82c: "sheet" here is an open surface body in the CAD model (it has an open border), not a drawing page or sheet metal stock, so "plade" would be the wrong sense; "åbent flademodel-legeme (sheet)" says it correctly. (other sense: sheet)
- `site/content` 0b9543c84f9f98c5: "cut" and "cuts" are verbs here (the operation cuts with a tool), correctly translated with the verb "skærer"; the glossary noun "snit" means one cutting action or the material removed. (other sense: cut)
- `site/content` 9b112e2358d46e30: "cuts" is a verb here ("One operation cuts one chain"), correctly translated with the verb "skærer"; the glossary noun "snit" means one cutting action or the material removed. (other sense: cut)
- `site/content` f5a138553060eacd: Here 'rib' is a ridge of uncut material left between two rows, not a thin wall that stiffens a part; 'forstærkningsribbe' would be wrong, and 'kam af ubearbejdet materiale' says the real meaning. (other sense: rib)
- `site/content` 4e756cf52ff053ee: In 'part-in-spindle WCS' the part is the workpiece held in the spindle during machining, not the finished piece; 'emnet' is right, and 'maskindel i spindlen' would read as a component of the machine. (other sense: part)
- `site/content` e30c999bba5ccdc1: 'Tool' and 'cutting data' occur only in the name of the app group 'Tool and cutting data', which stays in English as a screen label. (other sense: tool, cutting data)
- `site/content` 43bf9d5678a96d1f: "two tabs that overlap" is a verb for two tabs covering the same place, not the distance a closed cut continues past its start; "overlapper" is correct. (other sense: overlap)
- `site/content` f74371baaee0f646: "could cut into the finished wall" is a verb, not the noun for one cutting action; "skære ind i" is correct. (other sense: cut)
- `site/content` 4141db0db4230a2e: 'is cut over' is a verb (fræses hen over), not the noun 'snit'; 'a tool that fits' is a verb about tool size (passer til), not a mating fit 'pasning'; 'ribs' are uncut material left across the slot, not a designed stiffening wall, so 'forstærkningsribbe' would be wrong and 'ribber af uskåret materia (other sense: cut, fit, rib)
- `site/content` d7fb576ccdd97105: 'is cut' is a passive verb both times (the pocket or notch is milled: fræses), not the noun 'snit' for one cutting action. (other sense: cut)
- `site/content` 934c64a7840ff6c4: 'is cut forward' and 'is cut in reverse' are passive verbs (fræses forlæns / baglæns), not the noun 'snit' for one cutting action. (other sense: cut)
- `site/content` 591e6811f41c6f24: Here 'flange' is a thin projecting rim of a solid model stock in milling, wider than the body, not a bent sheet metal edge; 'kant' would read as an ordinary edge of the stock, and Danish 'flange' is the correct word. (other sense: flange)
- `site/content` 846ecb0a3412f4c5: "undercut" stands only inside the quoted program message, which stays in English; there it is part of a cutter type name ("undercut cutter"), not the undercut region or relief groove, and the Danish before the quote already says what the message means. (other sense: undercut)
- `site/content` d869eda891d5bf28: "is cut first/last" is the verb; Danish uses "skæres", while the glossary "snit" is the noun for one cutting action. (other sense: cut)
- `site/content` 9ceec604effa4ced: "is still cut" and "is cut first" are the verb; Danish uses "skæres", while the glossary "snit" is the noun for one cutting action. (other sense: cut)
- `site/content` cf0862074cd6beee: "permission to cut a kept part" is the verb; Danish uses "skære i", while the glossary "snit" is the noun. Outside this flag: "begrænsninger" for "boundaries" reads as restrictions; "afgrænsninger" may be better. (other sense: cut)
- `site/content` f7dcbfba8e3cf529: "2D Chamfer" is the name of the operation in the app and stays in English; the segment has no other use of the word chamfer. (other sense: chamfer)
- `site/content` 9a914c516a415a2b: Peck depth is the depth of one step; 'universal-dybdeboring' names a whole deep-hole drilling cycle, so it is the wrong technical sense for this value. (other sense: peck)
- `site/content` 385ae123edb933ef: The peck here is the depth a tap cuts before it backs out in a chip-break tapping cycle; 'universal-dybdeboring' is a deep-hole drilling cycle and would be wrong for tapping. (other sense: peck)
- `site/content` 6827f453031da546: "cuts holes" is the verb (skærer); the glossary word "snit" is the noun for one cutting action. (other sense: cut)
- `site/content` fd7933ddaaad1f07: "cuts the hole's axis" is the verb (skærer) and "uncut" is an adjective (uskåret); the glossary word "snit" is a noun. (other sense: cut)
- `site/content` 6bec3b4761a539f0: "it cuts one floor circle" is the verb (skærer); the glossary word "snit" is the noun for one cutting action. (other sense: cut)
- `site/content` 718381da37e1f5ff: "is cut with", "cannot cut", "is cut by" and "is cut like" are all verb forms (skæres, skære); the glossary word "snit" is a noun. (other sense: cut)
- `site/content` f4f5abed2ead3644: "cut" is a verb here (skæres), and "cut-off" is the parting operation (afskæring), not the noun snit. (other sense: cut)
- `site/content` f84a38ce5e6514a0: "cannot cut" is a verb here (kan ikke skære); the glossary word snit is a noun. (other sense: cut)
- `site/content` 041c3e25b9b64c71: "cuts every straight stretch to size" is a verb here (skærer på mål); the glossary word snit is a noun. (other sense: cut)
- `site/content` c054d8ce4837a2a2: "Cut" is only part of the wire's product name Berco Cut, which stays as it is. (other sense: cut)
- `site/content` 2e31c30b8993c825: Here 'cavity' is any recess that the electrode burns into the work, not a mould cavity; 'formværktøjshulrum' would wrongly limit it to mould tools, and 'hulrum' is the correct general word. (other sense: cavity)
- `site/content` 5b139e02df4f3f47: "blade flanks" are the two side faces of the parting blade, not the clearance face behind a cutting edge (frigangsflade); "sideflader" is right (other sense: flank)
- `site/content` a7ad0da6d1611d93: The origin here is the zero point of the coordinate system, 'nulpunktet (origo)'; 'referencepunkt' on a CNC machine is the machine reference (homing) point, a different point, so the glossary word would be wrong. (other sense: origin)
- `site/content` bcd9137df8421eac: The flank here is the side face of the parting blade that lies on the parting plane, 'sideflade'; 'frigangsflade' is the clearance face behind a cutting edge, so the glossary word would be wrong. (other sense: flank)
- `site/content` 7448d566858b953e: "drejegennemløb" already says turning pass: "dreje-" is the normal Danish compound form of "drejning", as in the glossary word "drejebearbejdning"; the checker missed the compound.
- `site/content` fc9bf8d3a87d5763: "drejegennemløb" already says turning pass: "dreje-" is the normal Danish compound form of "drejning", as in the glossary word "drejebearbejdning"; the checker missed the compound.
- `site/content` 2da9c4bf37c09ea1: "mesh" is already translated with the glossary word: "gitre" is the regular indefinite plural of "gitter", which the checker missed.
- `site/content` c4ca0036c56756e1: 'datum' is the work zero here (TrunnionWorkDatum, a point on the C platter centre), so 'emnenulpunkt'/'nulpunkt' is right and 'referencelinje' (a reference line) would be wrong. Not flagged, but check: 'maskindelsforskydning' for 'part offset' reads as an offset of a machine component; 'emneforskydn (other sense: datum)
- `site/content` 68ab599085c902de: The peck here is the step of a chip-break tapping cycle (G84 with Q); 'universal-dybdeboring' names a deep-hole drilling cycle and would turn the tapping cycle into drilling. (other sense: peck)
- `site/content` 6d3e8c2bae565e78: Boundaries here are the start and end of a thread cycle in the program, not a limit curve that restricts a toolpath, so 'begrænsning' would be wrong. (other sense: boundary)
- `site/content` 98dd9bbfb57ed41b: Q is the peck depth value of any canned cycle, tapping included; 'universal-dybdeboring' names a whole deep-hole drilling cycle, not the depth of one step. (other sense: peck)
- `site/content` 933d984cf630f6be: peck: here it is the depth of one peck in mm, a cycle value; 'universal-dybdeboring' names a whole deep-hole drilling cycle, so it would be wrong for a depth. 'dybden pr. trin (peck)' is correct. (other sense: peck)
- `site/content` 2ad43b5931eee699: origin: here it is the zero from which the output rounding steps count; 'referencepunkt' is read on a CNC machine as the machine's reference (homing) point, so it would be wrong. 'nulpunkt' is correct. (other sense: origin)
- `site/content` 32d2b016fc9e9542: part: the hooks run for the workpiece being made (feeder, station transfer); 'maskindel' is read as a component of the machine itself, so it would be wrong here. 'emnet' is correct. (other sense: part)
- `site/content` 2adb86149f35a42d: The pecks here are the steps of a tapping cycle (G84 with Q); 'universal-dybdeboring' names a deep-hole drilling cycle and would be the wrong operation. (other sense: peck)
- `site/content` 23e032b79f19a45d: The peck here is the depth per step of a chip-break tapping cycle; 'universal-dybdeboring' names a drilling cycle, not a tapping step or its depth. (other sense: peck)
- `site/content` 1adaeb58edbaaa07: Peck depth is the depth of one step, the value of the Peck depth field; 'universal-dybdeboring' names a whole drilling cycle, not this value. (other sense: peck)
- `site/content` 713c9435afd721bf: The cavity here is an internal void in a mesh solid, described by an inward shell; 'formværktøjshulrum' means a mould cavity and would be wrong. (other sense: cavity)
- `site/content` 013bf1aa3e52071d: The origin here is the zero point of the work coordinate system, in Danish 'nulpunkt'; the glossary word 'referencepunkt' is the machine reference (homing) point in CNC use, so it would be the wrong point. (other sense: origin)
- `site/content` 31fa774f61608f69: The typed origin is the zero point of the work offset, in Danish 'nulpunkt', matching 'nulpunktforskydning' in the same segment; the glossary word 'referencepunkt' is the machine reference (homing) point in CNC use. (other sense: origin)
- `site/content` 2448520df567962d: "cuts" is a verb here ("cuts nothing"), correctly translated as "skærer intet"; the glossary noun "snit" means one cutting action or the material removed. (other sense: cut)
- `site/content` e43a951767aa378c: "cut" here is an attribute of path length (distance moved while cutting, as opposed to rapid), not one cut or the material removed; "skærelængder" beside "ilgangslængder" says this, while "snit" would point to the length of a single cut. (other sense: cut)
- `site/content` bf3e9511b3cfe5cb: "cut time" is the time spent cutting, as opposed to rapid time, not one cut or the material removed; "skæretid" is the normal Danish shop term for it. (other sense: cut)
- `site/content` afae7d95f25a8c21: The text already uses the glossary word: "værktøjsnumre" is the regular plural of "værktøjsnummer", which the checker missed.
- `site/content` b88ddbaec3b11ced: part: 'cutting part' is the cutting portion of the tool ('skærende del'), not a workpiece, so 'maskindel' would be wrong. taper: here it is part of a cutter name, and 'konisk fræser' is the normal Danish name, with the adjective of 'konus'; the nouns 'konus'/'konicitet' name the cone or the amount o (other sense: part, taper)
- `site/content` d5c6b3fa7eededc2: cut: a verb here ('cutters cut an undercut'), correctly translated 'skærer'; the glossary noun 'snit' means one cutting action. (other sense: cut)
- `site/content` 063b7502208ffed3: fit: a verb here (the shank fits the selected clamp), correctly translated 'passer i'; the glossary noun 'pasning' means the tolerance fit of mating parts. (other sense: fit)
- `site/content` 7cc382ca03c8d5aa: An ER50 collet chuck is a milling tool holder (spændetangsholder); centrerpatron is a jawed lathe chuck, the wrong device here. (other sense: chuck)
- `site/content` 5783bbb3ad67bd79: A shrink-fit chuck is a tool holder that grips the shank by heat shrinking (krympeholder); centrerpatron is a jawed lathe chuck, the wrong device here. (other sense: chuck)
- `site/content` 438ccd7f680ee75b: A hydraulic expansion chuck is a milling tool holder (ekspansionsholder); centrerpatron is a jawed lathe chuck, the wrong device here. (other sense: chuck)
- `site/content` 92ad4e6f58724899: An ER chuck is a collet holder for a cutting tool (spændetangsholder); centrerpatron is a jawed lathe chuck, the wrong device here. (other sense: chuck)
- `site/content` 30d749dc47529e25: The flange here is the collar of a tool holder at the taper, in Danish also flange; kant means an edge or a bent sheet metal edge and would be misread. (other sense: flange)
- `site/content` edc6084822f90412: Clamp is a verb here: the holder grips the tool shank (spænder); spændejern is a clamp device that holds the workpiece down. (other sense: clamp)
- `site/content` 9c2251283e5712a8: Already uses the glossary word: "værktøjsnumre" is the regular indefinite plural of "værktøjsnummer"; the checker missed the inflection.
- `site/content` ccd7e78983ff28b8: Already uses the glossary word: "værktøjsnumrene" is the definite plural of "værktøjsnummer"; the checker missed the inflection.
- `site/content` b604ab5ca5c5dbeb: Already uses the glossary word: "værktøjsnumre" is the regular indefinite plural of "værktøjsnummer"; the checker missed the inflection.
- `site/content` b2437dc0a686bd92: Already uses the glossary word: "værktøjsnumre" is the regular indefinite plural of "værktøjsnummer"; the checker missed the inflection.
- `site/content` 4fcf5f959fd61298: The text already uses the glossary word: "værktøjsnumre" is the regular indefinite plural of "værktøjsnummer"; the checker missed the inflection.
- `site/content` 7fe68f312a9c0328: The datum here is a placement with X, Y, Z and three turns, not a line; 'referencelinje' (reference line) is the wrong technical sense, and 'referencepunkt' is right. (other sense: datum)
- `site/content` ddd1a197cbbc5645: 'turning work' is the workpiece that the 4th axis rotates about X as it indexes, not lathe machining; 'det drejende emne' says this. (other sense: turning)
- Read 3, 61 segment(s) (01c660d7 029e556a 03bd26b9 046a547c 12e61efc 13764040 2175b17b 26e98933 3671eff2 3ba37109 3d0eaece 3f48fad1 433460c8 44e732d1 468e4a09 4a988766 4c100009 5159ded5 56a805a8 5b018240 5fd8069a 6279bcc6 6e3f3201 701eddd2 71760ffb 73142445 7738fae3 79320440 7bea6a60 81e360a8 834278b6 88a0e809 8a577ede 902b0cce 91630aa3 958187b8 9abf686b aba59a8f ad0fb9ef b2d7df42 b4a062bb b6b24fd4 bbb25950 bdbb333b c054d8ce c0dfc4d2 c1938383 c79bb4d8 c7fade81 c8b494c4 cebc4914 d57619ef d838af5b d8f791ad d9d7d849 e56744d6 e5d16463 f38dd8a3 f4071129 fa8f2209 fc8f0dfb): the origin is the zero point of the WCS, a plane, the stock or the model, which is 'nulpunkt'; 'referencepunkt' is the machine reference (homing) point. (other sense: origin)
- Read 3, 23 segment(s) (056d9637 373053de 6a91cebe 702893b2 706c6e4f 75e51b9e 7bd7fed5 7d87df8b 896f35fb a5cf1440 a7fc9215 a8bc44d8 c495255a ca2e9465 d93f1821 ddbc6f50 ef7b402e efe2b953 f16e317a f7917fff f7b929f5 fd303bbe ff7ec6cc): here it is a height or a plane that the tool goes to, 'sikker højde' (on the lathe 'sikkerhedsplan'); 'sikkerhedsafstand' is a distance. (other sense: clearance)
- Read 3, 6 segment(s) (08a0052f 212a268b 9766c860 a18356b4 bbf42e05 cc125f62): 'universal-dybdeboring' is the name of one control cycle; peck drilling in general is 'dybdeboring i trin'. (other sense: peck)
- Read 3, 5 segment(s) (31e22f29 a3c48a34 c9a1f6b7 d344f7ca e607200b): a level, a face or a point is meant, not a reference line ('referencelinje'). (other sense: datum)
- Read 3, 1 segment(s) (c85144cd): all tool offsets are meant, not only the length offset ('værktøjslængdekorrektur'). (other sense: offset)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 577 uses, 440 ok, 137 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8585 uses, 7252 ok, 1311 other sense, 22 violations.

## Time and tokens

Without read 3 and read 4: their tokens were not recorded.

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 440 | 3409082 | 3780373 | 1091521 | 24.93 | 112 |
| glossary | 68 | 272 | 417076 | 934014 | 38882 | 4.30 | 7 |
| read1 | 102 | 408 | 2442454 | 3077444 | 180698 | 23.77 | 29 |
| read2 | 102 | 412 | 2362746 | 3117414 | 135264 | 22.23 | 21 |
| retry | 8 | 32 | 63162 | 127993 | 5905 | 0.32 | 2 |

Wall time: 2026-12-23 11:54 PST to 2026-12-23 12:58 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 197 segments | 2 / 12 / 11 / 3 |
| 3, 42 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 1 / 2 / 0 / 0 |

Class A:

- `c359cb21`: Jog there meant at the stop, not to it; top is the program start, not Z top; load stop read as cargo loading.
- `48cae51c`: Said move the stock; the fixture is what is moved.
- `413ecf4c`: 'plunges under it' could read as plunging under the part.

Class B:

- `54bd2f2c`: Z stop read as a halt; it is the end of travel (endestop).
- `316baf6c`: 'kendes igen' means is recognised; the axis position is known again.
- `861924e9`: Column lists machine files; draft said none for a particular control. Old wording of the table restored.
- `413ecf4c`: C-stempel reads as a physical piston or punch; it is the C value that the program states.
- `23b285a1`: Part turned about Y read as already turned; it rotates about Y. Guide chain and bull-nose terms made uniform.
- `aabcdda6`: 'leder' means conductor or manager; a guide is a ledekæde. Two bull-nose words in one paragraph made one.
- `e21de92a`: Said remove the workpiece blank; it is only the material above the part.
- `5fe489ae`: feltmotor is an electric motor, here the height-field simulation; side-on read as clamped from the side.
- `158251b7`: Takes it down read as pulling the tool down; the stick-out gets shorter.
- `2a42cfaa`: Workholding stop is anslag, not a halt; 'redeleje' is no shop word for the nest of a soft jaw.
- `2aa76d08`: Draft held back the farther object; the post is held and the message gives the distance.
- `8c4f01fb`: 'dens' pointed to the vise; the seat side belongs to the stock.
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 579 uses, 442 ok, 137 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8853 uses, 7478 ok, 1352 other sense, 23 violations.
- Violations in the segments of this run: 3 ("tool number" 2, "plunge" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: *Frigangsflade* for the flank of a V-bit is the clearance face of a tool.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. The final pass found two sentences merged into a wrong conditional ("...buer**, hvis buerne ikke kan skrives. CamCraft bruger da..."); the sentence split of the English was restored, and the page rebuilt.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/da.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/da.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "hver bogen" (German leak / Danish "book") -> "hver bue" ("each arc").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 586 uses, 447 ok, 139 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
