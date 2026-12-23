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

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 12 class A in 5125 warning segments (0.23 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 3 / 10 (13) | 0 / 3 (3) | not run | 2 / 6 |
| site/content | 4738 | 4709 | 29 | 49 / 83 (132) | 12 / 30 (42) | not run | 12 / 118 |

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
- `site/content` db06a443fae43de9: "work datum" here is the work zero of the project, a point; "referencelinje" is a reference line on a part, so it would be wrong here. "referencepunkt for arbejdsemnet" is right. (other sense: datum)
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

## Check

- `docs/user-guide`: 2 page errors, 0 segments missing; glossary: 577 uses, 456 ok, 121 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8585 uses, 7331 ok, 1232 other sense, 22 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 440 | 3409082 | 3780373 | 1091521 | 24.93 | 112 |
| glossary | 68 | 272 | 417076 | 934014 | 38882 | 4.30 | 7 |
| read1 | 102 | 408 | 2442454 | 3077444 | 180698 | 23.77 | 29 |
| read2 | 102 | 412 | 2362746 | 3117414 | 135264 | 22.23 | 21 |
| retry | 8 | 32 | 63162 | 127993 | 5905 | 0.32 | 2 |

Wall time: 2026-12-23 11:54 PST to 2026-12-23 12:58 PST. List price is what the tokens would cost on the API; the run used a subscription.
