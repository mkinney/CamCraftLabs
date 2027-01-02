<!-- provenance: report of the full docs translation run (xlate-hu-job); made by the driver, our own text. -->
# CamCraft docs in Hungarian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `43d50b41e4`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/hu` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/hu/user-guide` and `pilot/docs-full/hu/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: a third meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" below). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 2 / 11 (13) | 1 / 2 (3) | 0 / 2 (2) | 0 / 4 |
| site/content | 4738 | 4738 | 0 (29 in the first report) | 38 / 71 (108) | 8 / 22 (30) | 1 / 7 (7) | 8 / 87 |

No segment is open: `status` and `check` find a translation for each segment of both parts, also for the 29 that the first report counted as refused.

## Read 3

A script listed every segment whose English holds a warning, a prohibition, "only", "not", "never", "must", an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision: 3447 of the 5239 different segments (303 of the user guide, 3144 of the site). They were read in 43 parts of about 80, each by a fresh Claude Opus reader with the translator rules and a list of errors that came back in earlier reads. The readers were subagents of the job's own session, not separate `claude -p` runs; their tokens are not in the table below.

- **How the read was controlled.** Each reader wrote down, for each segment, the English words that carry the instruction and the Hungarian words that carry the same; all segments are in these logs. Each part also had 4 planted errors (a "not" or "only" dropped, a side, an order or a limit turned round), which were only in the readers' copies. The readers found 164 of 172. Of the 8 that they missed, 4 drop the word *csak*, 3 drop a *nem* (in two of these the meaning stays the same) and 1 has *minden* for *egyetlen*. The true text of the 172 planted segments was read in 2 more parts.
- **A word count for "only" and "not".** Because the readers missed *csak* most often, a script compared the number of these words in the English and the Hungarian of each listed segment. It found no lost word: the segments that it listed are program messages that stay in English, or say the same in other words.
- **Result.** 1 segment of class A and 9 of class B. Each was checked beside the English; 9 were corrected. One of class B was not applied: `c39cab9d39277395` calls feed moves past the end of the stock *üresjárat*, which is the glossary word for that. Because class A is not above 10, there was no read 4.
- **Class A.** `f179920751f54150` (command line page): the collision check of the machine parts was limited to collisions between the machine's own parts. The English has no such limit.
- **Class B.** `dd74d35f1867fe1e` and `2175b17b72b9872a` (the ends of the wire cut are clear of the material, not idle moves), `a43bcce1468e054a` (a body as a spindle or a lathe body, not placed like one), `51ebf73846597ecb` (tabs of the program, not holding tabs), `4e082cb9ebe9c70f` (does not reset the tool life, not "does not restore"), `2cf3eb8651d20a38` (take the finishing cut, not complete the job), `e8231c48e2f66858` (a cone and square shoulders, not conical shoulders), `16b775f54dd06156` (material left over, not an allowance).
- **The same errors in other segments, corrected too and not counted above.** Material left over: `1c7d38110b0481f6`, `4f07c066e2a3126e`. The finishing cut: `e94dd814fe9dd6fb`, `b80d8b611b6182ae`.
- **Page errors.** Three references on the Agie page did not have the words of their headings. The headings `6e541e7705d8f899` and `2c427be828a44350` and the reference in `85791cf4a8324cc6` agree now.

This is still a machine read. It does not replace the native review.

## Glossary flags kept, with the reason

- `docs/user-guide` e56744d6c29ea158: "Installed work datum" is the work zero set on the control, not a reference feature that dimensions are measured from; "munkadarab-nullpont" is the correct term and "bázis" would read as a reference surface on the part. (other sense: datum)
- `docs/user-guide` a546f03ca0b7cfef: "joint branch" is the solution branch of the rotary axis angles (machine kinematics), not an assembly relation or a weld joint; "kötés" (connection, bond) would be wrong, "csuklóág" is right. (other sense: joint)
- `docs/user-guide` a2b31a736f72dc2b: "hornyokat" is the regular plural accusative of the glossary word "horony" (the stem drops the second o: horony, hornyok, hornyokat); the checker missed the inflection.
- `docs/user-guide` c7fade81899dc8ed: "in the air above the part" is the place clear of material where the program wrongly cuts, not an air-cutting move at feed; "üresjárat" (idle motion) would be the wrong sense, "a levegőben" is right. (other sense: air)
- `site/content` cf998bdaee91ea10: "cuts" is a verb here (CamCraft machines the part wrongly), not one cutting action or its removed material; "munkálja meg" is the correct verb and "fogás" would be wrong. (other sense: cut)
- `site/content` c481c411aa2dc11f: Facing here is the milling recipe (listed with squaring and pockets, apart from lathe), which is "síkmarás"; the glossary word "oldalazás" is the lathe facing operation and would be the wrong technical sense. (other sense: facing)
- `site/content` 6e3c905c9651ebfc: "The path check" is the check of the file path under the server's working directory, not a toolpath; "útvonal" is the correct word and "pálya" would be wrong. (other sense: path)
- `site/content` f7e1e3069483f867: "a .cps path" is the file path of a post script, not a toolpath; "útvonal" is the correct word and "pálya" would be wrong. (other sense: path)
- `site/content` db06a443fae43de9: "project work datum" is the work zero of the project, not a reference feature on the part; "munkadarab-nullapont" is correct and "bázis" would read as a datum surface (known error). (other sense: datum)
- `site/content` 37987df46495070e: "3D Pocket" is the app's operation name, listed with Parallel, Scallop, Morph and Pencil, and operation names stay in English. (other sense: pocket)
- `site/content` 15c4a1fabf3497d7: 'Setups' is the name of an app page and stays in English; 'controls' are the app's UI controls (kezelőelemek), not the CNC control unit, so 'vezérlő' would be the wrong sense. (other sense: setup, control)
- `site/content` edbd2b01c6add0bf: Facing here is the general/milling operation (turning has its own separate item on this page); Hungarian 'oldalazás' is the lathe term for facing, so 'síkmarás' is the correct word. (other sense: facing)
- `site/content` c070efa2726c6d6c: The text already uses the glossary word: 'hornyot' and 'hornyok' are regular inflections of 'horony' (the stem drops the vowel), which the checker missed.
- `site/content` 69b57a146f0269d5: Facing here is the milling operation that cuts the top face before the depth cuts; 'síkmarás' is the correct milling word, while the glossary word 'oldalazás' means facing on a lathe. (other sense: facing)
- `site/content` fe94cb688c26dfc8: The supported cuts are wire EDM cuts (types of wire cutting), so 'vágás' is correct; the glossary word 'fogás' means a chip-removing pass or depth of cut of a cutting tool and is wrong for wire EDM. (other sense: cut)
- `site/content` 8e7dfc6fbaee0390: "not part of the Classic control generation" means "not belonging to it", not a workpiece; "nem részei" is correct and "alkatrész" would be wrong. (other sense: part)
- `site/content` dfd02a7d435df612: "hornyokban" is the correct plural inessive of the glossary word "horony" (the stem drops the second o: horony > hornyok); the checker missed the inflection.
- `site/content` 679fda38b2b13ba8: Facing stands next to squaring here and means milling the top of the stock flat: "síkmarás" is the milling word, while "oldalazás" is facing on a lathe and would be the wrong technical sense. (other sense: facing)
- `site/content` 2589455e59dd10fd: "hornyot" is the accusative of the glossary word "horony" (the stem drops the second o), so the glossary word is already used; the checker missed the inflection.
- `site/content` c30b537f2f585d18: "hornyokat" is the regular plural accusative of the glossary word "horony" (the stem drops the second o), so slot is already translated with the glossary word.
- `site/content` fd747726829d254c: The text already uses the glossary word: "hornyot" is the accusative of "horony" (the stem drops the o), which the checker missed.
- `site/content` e8ea866d679caef3: "air" here is empty space without stock, as CamCraft reads it, not a feed move that removes nothing; "üresjárat" (idle running) would be the wrong sense, and "üres teret (levegőt)" is correct. (other sense: air)
- `site/content` 1a362ffef5dfdbbf: Facing here is a milling operation on a block; 'oldalazás' is the lathe word for facing an end, so 'síkmarás' is correct. (other sense: facing)
- `site/content` 0f04209110757918: Block here is the solid block of stock, not a line of an NC program; 'mondat' means only the NC line, so 'tömb' is correct. (other sense: block)
- `site/content` 26eea78a84834cc9: Drill here is a verb (to drill a hole pattern); 'fúró' names the cutting tool, so 'fúrása' is correct. (other sense: drill)
- `site/content` cc125f624815d9ba: Drill here is the name of a cycle, the drilling operation; 'fúró' names the cutting tool, so 'fúrás' is correct. (other sense: drill)
- `site/content` 4b181c4b8a913e65: "takes the tilted-tool path" means the check uses its tilted-tool branch (code path), not a toolpath; "pálya" would wrongly say that the tool moves along another toolpath. (other sense: path)
- `site/content` 7dfbdcf9778363dd: "allowance" here is the permitted deviation of the gouge check, from which the excess mesh error is deducted, not material left on a surface; "ráhagyás" would wrongly say stock is left, and "megengedett eltérés" is correct. (other sense: allowance)
- `site/content` 8a82a493123c9c51: "Rotary" occurs only in the operation name Rotary Parallel, which stays in English; the A axis itself is translated as "A tengely". (other sense: rotary)
- `site/content` e94dd814fe9dd6fb: "Rotary" occurs only in the operation names Rotary Parallel and Rotary Offset, which stay in English. (other sense: rotary)
- `site/content` 3cebcf0cc2fee6b9: This is a milled face on an indexed 3+2 setup; 'oldalazás' is the lathe word for facing (turning the end face), so 'síkmarás' is the correct milling term. (other sense: facing)
- `site/content` 5219e3c6cc9315ce: 'Joint angles' are the angles of the machine's rotary axes in the kinematic chain; 'kötés' means a fastening, weld or assembly joint, so 'csuklószögek' is correct. (other sense: joint)
- `site/content` 413aa0151f1c018f: 'Joint state' is the previous position of the rotary axes in the kinematic solver; 'kötés' means a fastening, weld or assembly joint, so 'csuklóállapot' is correct. (other sense: joint)
- `site/content` c93301a1e0d06c29: "Rotary" occurs only in the operation names Rotary Parallel and Rotary Guided, which stay in English; the text names no rotary axis or table. (other sense: rotary)
- `site/content` af51598d694ffbdf: slot: the text already uses the glossary word; "hornyot" is the regular accusative of "horony" (the stem drops its second o), which the checker missed.
- `site/content` 42a350d7ea0a95aa: 'clearance radius' is a radius measured from the rotary axis, not a gap or distance; 'biztonsági sugár' is correct and 'biztonsági távolság' would name a distance instead. (other sense: clearance)
- `site/content` e2525274ecc70619: 'Rotary' occurs only in the operation name Rotary Guided, which stays in English; 'rotation axis' is correctly 'forgástengely'. (other sense: rotary)
- `site/content` 41d1c84fb8cc3776: 'is cut all the way round' is a verb (the tool machines the edge loop), not the noun for one cutting pass or depth of cut that 'fogás' names; 'munkálja meg' is correct. (other sense: cut)
- `site/content` 17f193c08d05cdff: 'clearance' here is the clearance height, a Z level in a list of heights; 'biztonsági távolság' names a distance or gap, so 'biztonsági magasság' is the correct term. (other sense: clearance)
- `site/content` 1545a530931d1f3c: "Zero" is the number value 0 of the Floor stock field, not a reference point; "nullapont" would be wrong. (other sense: zero)
- `site/content` f889a7577997e5cb: "Zero" is the allowance value 0, not a reference point; "nulla" is correct and "nullapont" would be wrong. (other sense: zero)
- `site/content` 7d6d5495ea1cf367: This is face milling of the stock top on a mill; "oldalazás" is the lathe word for facing the end of a turned part, so "síkmaró" is correct. (other sense: facing)
- `site/content` 9c6ffc8dc0b0c80a: The facing rows and facing area belong to a face milling operation; "oldalazás" is the lathe word for turning an end face, so "síkmarási" is correct. (other sense: facing)
- `site/content` 57757270fec7258c: Facing here is a milling operation (rows, levels, flutes, shank); 'oldalazás' is the lathe word for facing the end of a turned part, so 'síkmarás' is the correct term. (other sense: facing)
- `site/content` 6ba8994850fe548f: Staged facing here is face milling with a stepover and stepdown; 'oldalazás' is the lathe word for facing, so 'síkmarás' is the correct term. (other sense: facing)
- `site/content` ebaae1fef03f6bf4: 'air side' is the side of the run that is clear of material, and the tool cuts there; 'üresjárat' (feed motion that removes nothing) would say the opposite, so 'anyagmentes oldal' stands. (other sense: air)
- `site/content` a331496251762211: 'toward air' is the empty space beside the part, not a tool motion; 'üresjárat' would be the wrong sense, so 'anyagmentes tér' stands. (other sense: air)
- `site/content` db349a577a7dcb94: 'lead-in air' is the material-free space around the lead-in where the ramp fits, not an air cut; 'üresjárat' would be the wrong sense, so 'anyagmentes tere' stands. (other sense: air)
- `site/content` a5883648d8468020: "in air" here means the lead extends clear of the material, past the open ends; "üresjárat" would read as an air cut or idle motion, a known error. "az anyagon kívül, a levegőben" says it correctly. (other sense: air)
- `site/content` a7f2a7cefda3027d: "offset" occurs only in "Offset rings", the name of a strategy option in the app, which stays in English; no shift or stored correction is meant. (other sense: offset)
- `site/content` 6a1e2882052e2b99: "Pocket" occurs only as a name: the old "Pocket Adaptive" strategy and the Pocket operation ("a tilted Pocket"); names stay in English. (other sense: pocket)
- `site/content` d922d01f33d8629f: "merül be" is the finite form of "bemerül" (glossary "bemerülés") with the verb prefix separated by Hungarian word order; the checker missed it.
- `site/content` ce5d6f8385f957b9: "merül be" is the finite form of "bemerül" (glossary "bemerülés") with the verb prefix separated by Hungarian word order; the checker missed it.
- `site/content` b3a8c37f70b674b2: "in air" / "from the air" is the space clear of the stock where the tool enters, not an air cut; "üresjárat" (idle feed motion) would be the wrong sense. (other sense: air)
- `site/content` a47340126e21222b: The text already uses the glossary word: "hornyok" is the regular plural of "horony" (the stem drops the o), which the checker missed.
- `site/content` 62ed92d0bc28cb04: "in air all round" says where the outer edge lies (clear of the stock), not a tool motion; "üresjárat" would be the wrong sense. (other sense: air)
- `site/content` f2eecee82920be51: "goes down in air outside the stock" names the place clear of material where the entry descends, not an air cut; "üresjárat" would be the wrong sense. (other sense: air)
- `site/content` b2688729327d177d: "in air" means clear of material, outside the stock edge; "üresjárat" (idle or air-cut motion) is the wrong sense, and "a levegőben, anyagon kívül" is exact. (other sense: air)
- `site/content` 12514f8ba73a089e: "through air" is the empty space that the feed chord crosses, next to already-cut material; it names a place, not an "üresjárat" motion, so "levegőn át" is correct. (other sense: air)
- `site/content` 591e6811f41c6f24: "in air", "air entry", "air lead" and "air room" all mean the free space outside the stock; "üresjárat" would read as an air cut or idle motion, so "levegőben" is correct. (other sense: air)
- `site/content` 373eb99b1531d075: "Plunge" is here only the name of an option of Entry > Type in the app, next to Helix, Ramp and Arc; app labels stay in English. (other sense: plunge)
- `site/content` a218a15ff2eaa3d6: slot and groove are already 'hornyot', the regular accusative of 'horony' (the stem drops the o); zero is the numeric value 0 of Floor radius (a flat floor), not a reference point, so 'nullapont' would be wrong. (other sense: zero)
- `site/content` 846ecb0a3412f4c5: undercut occurs only inside the quoted message that the program prints, which must stay in English; the Hungarian text around it has no undercut to translate.
- `site/content` 5ba32f13db1fc554: groove is already 'hornyok', the regular plural of 'horony' (the stem drops the o), which the checker missed.
- `site/content` b7afacb6ab3b4ed8: "air side" is the side of the chain that is clear of material, not a feed move in empty space; "üresjárat" (idle or air-cutting move) would be the wrong sense, and "anyagmentes oldal" says it correctly. (other sense: air)
- `site/content` bbf42e05fbc80368: 'air' is the empty gap between the R plane and the hole mouth, a distance that is not counted; 'levegő' is right, 'üresjárat' would name a tool motion. (other sense: air)
- `site/content` 0b9fe0ce12b7bbc5: 'never air' means the space is not taken as empty of material; 'üres tér (levegő)' is right, 'üresjárat' would name a tool motion at feed. (other sense: air)
- `site/content` c0d12a1be36ccd70: 'cuts' is a verb here (the strategy machines the hole), translated as 'forgácsolja' / 'forgácsolja ki'; the glossary 'fogás' is the noun for one cutting pass. (other sense: cut)
- `site/content` 718381da37e1f5ff: "roughing" occurs only in "Rest roughing", the name of an app option (the same label as token ⟦3⟧), so it stays in English like Offset shells and Offset rings. (other sense: roughing)
- `site/content` a07c6788fb0fb4eb: "Retract" occurs only in the app field name Retract Z, which stays in English; the segment has no retract move to translate. (other sense: retract)
- `site/content` 555a0e37811d025c: slot is already translated with the glossary word horony: "hornyot" (accusative) and "hornyokat" (plural accusative) are its regular inflections with the stem vowel dropped, which the checker missed.
- `site/content` 37d2eed92e507526: "clearance plane" is a plane at a set height, and its standard Hungarian CAM term is "biztonsági sík"; the glossary's "biztonsági távolság" names a distance or gap, so it would be the wrong word here. (other sense: clearance)
- `site/content` 28adb0c52fe2992f: "dwell" is already translated with the glossary word: "várakozási idejét" is the possessive accusative of "várakozási idő" (stem change idő -> idejét), which the checker missed.
- `site/content` 78567176cf274d26: The whole segment is the opening of a message that the program prints, so it stays in English; 'contour' and 'part' are words of that printed text, not running text to translate. (other sense: contour, part)
- `site/content` 706c6e4fa5f64fde: Lathe facing on the turning page: 'síkmarás' means face milling (a milling operation), the wrong technical sense here; 'oldalazás' / 'oldalazva' is the correct turning word for both 'Facing' and the verb 'faces down'. (other sense: face)
- `site/content` 33a3f19557ca7206: 'turning' is the verb here: the live tool rotates ('a szerszám forog'); it is not lathe turning, so 'esztergálás' would be wrong. (other sense: turning)
- `site/content` 874b6c88353af466: All flagged terms stand only inside quoted program messages, which stay in English by rule; 'face' is also a verb there (to face on a lathe), not milling 'síkmarás'. The other terms have their glossary sense but are not translated. (other sense: face)
- `site/content` 480bc88d36c2a633: All flagged terms stand only inside quoted program messages, which stay in English by rule; 'stock' is also the allowance in 'stock to leave' and material to remove, not the raw blank. 'stepdown' and 'roughing' have their glossary sense but are not translated. (other sense: stock)
- `site/content` 6cb54d05cf66a689: The text already uses the glossary word: 'hornyot' is the accusative of 'horony' (the stem drops the second o), which the checker missed.
- `site/content` 33cf44bf810836a8: All flagged terms stand only inside quoted program messages, which stay in English by rule; also 'fit' is a verb (to have room), 'cut' is a verb ('cuts no band') and 'stock' is the allowance in 'stock to leave'. 'groove', 'floor' and 'stepdown' have their glossary sense but are not translated. (other sense: fit, cut, stock)
- `site/content` c52e74bf06f6b4ec: All flagged terms stand only inside quoted program messages, which stay in English by rule; also 'part' is the verb (to part off), not a workpiece, and 'air' is the empty space past the bar, not an air cut. 'plane' and 'stepdown' have their glossary sense but are not translated. (other sense: part, air)
- `site/content` 6cc189d73e99581e: Already uses the glossary word: "várakozási ideje" is the possessive form of "várakozási idő" (idő -> ideje), which the checker missed.
- `site/content` 54b3d2fc0122ba82: "hornyot" is the accusative of the glossary word "horony" (the stem drops the second o: horony -> hornyot); the checker missed the inflection.
- `site/content` c494ddb96f51b0ae: "oldalazás" is facing on a lathe (turning the end face); here Face is the milling operation that clears levels around protected items, so "síkmarás" is the correct term. (other sense: facing)
- `site/content` 96851b95f1cc5800: "Facing the stock down" is milling the stock top flat here; "oldalazás" is the lathe term for facing an end, so "lemunkálása síkmarással" is the correct milling wording. (other sense: facing)
- `site/content` c0dfc4d273410842: "any part of the stock" means any portion of the stock, not a finished workpiece; "bármely része" is correct and "alkatrész" would be wrong. (other sense: part)
- `site/content` 8a577ede2741db68: "alignment controls" are UI controls of the app's setup panel; "kezelőelemeivel" is the right word, while "vezérlő" would read as the CNC control unit. (other sense: control)
- `site/content` 0b6fdfb0e7c63734: "pocket" here is a tool magazine pocket (reserved pockets, probe pockets), not a milled recess; "szerszámtárhely"/"tárhely" is the right word and "zseb" would be wrong. (other sense: pocket)
- `site/content` 7b2a393e3c942ce4: "fit" is a verb here (the inserts that suit the holders), not the noun for a mechanical fit or a curve fit; "illeszkedő" says this correctly and "illesztés" would be wrong. (other sense: fit)
- `site/content` 1aab8e1872d880ed: "tools" are the software tools of the MCP server, not cutting tools; "eszköz" is correct and "szerszám" would read as a cutting tool. (other sense: tool)
- `site/content` 8c6f13abb552d84f: The cutting data is for a plasma torch, which melts the plate and makes no chips; "forgácsolási adatok" means chip-removal data, so "vágási adatok" is the correct term. (other sense: cutting data)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 539 uses, 429 ok, 109 other sense, 1 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7890 uses, 6776 ok, 1078 other sense, 36 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 450 | 3537880 | 4031187 | 1209268 | 26.65 | 112 |
| glossary | 51 | 204 | 315960 | 704429 | 27866 | 3.23 | 6 |
| read1 | 102 | 408 | 2518429 | 3156198 | 172805 | 24.24 | 28 |
| read2 | 102 | 408 | 2439304 | 3140337 | 131663 | 22.78 | 23 |
| retry | 14 | 56 | 115742 | 226142 | 13364 | 0.62 | 2 |

Wall time: 2026-12-23 11:54 PST to 2026-12-23 13:45 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 197 segments | 0 / 7 / 5 / 2 |
| 3, 42 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class B:

- `54bd2f2c`: "The reader" (program parser) was "az olvasó", which reads as the person reading the guide.
- `a2b06200`: Relative clause hung on the plunge; it is the thin floor, rim or wall that the grid cannot tell from air.
- `c2c8f0eb`: Rapid "back down into" a hole read as moving backwards, "down" was lost; bull mill term also unified.
- `b9025335`: List followed "nem ír % sort", so sequence numbers, arcs and the rest read as not written.
- `f9e704d4`: "Cut in shorter pieces" means the move is split; it said the cut is taken in shorter pieces.
- `25f0abae`: "Can be missed" (not detected) was "elmaradhat", which says the engraving may not be made.
- `5fe489ae`: Field engine was a "motor"; tilted turn and skew turn had the same word, though one is allowed and one refused.
- `fa5dcdbb`: 'standing' is upright, not stationary.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 541 uses, 431 ok, 109 other sense, 1 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8117 uses, 6976 ok, 1106 other sense, 35 violations.
- Violations in the segments of this run: 0.

Open for a native reader: The lead of a pass is *rávezetés* in the text and *ráállás / leállás* in headings. Multi-start is worded in two ways.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. The final pass found a corrupted word and a stray English word in the new paragraph ("vissz Olv as" for "visszaolvas", "opening" for "nyílás"); both were corrected, and the page rebuilt.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/hu.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/hu.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: restored omitted "(STEP-modell)", fixed "egyenes falakkal" ("with straight walls") -> "egyenes falakként" ("as straight walls"), and fixed "miért nem írhatók" -> "miért nem íródtak ki".

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 546 uses, 435 ok, 110 declared another sense, 1 violations.

This is not a native review. Tokens and time were not recorded.
