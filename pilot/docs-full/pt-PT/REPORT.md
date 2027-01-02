<!-- provenance: report of the full docs translation run (xlate-pt-PT-job); made by the driver, our own text. -->
# CamCraft docs in European Portuguese (pt-PT): full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7b82217c0d`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/pt-PT` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/pt-PT/user-guide` and `pilot/docs-full/pt-PT/site` (`build --target labs`).
- Tag: the tool and the glossary name this language `pt`, so the page folders inside `pilot/docs-full/pt-PT/` are `pt/`; the memory is `pilot/docs-full/memory/pt-PT`.
- Made from the finished pt-BR translation: regional words and spelling changed, then the full meaning read against the English as for every language.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like: see "Read 3". Then `build` and `check` again.

The rule of the run did not ask for read 3. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 4 class A in 5139 warning segments (0.08 in 100). Read 3 was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 2 / 4 (6) | 0 / 1 (1) | 1 / 2 (3) | 2 / 3 |
| site/content | 4752 | 4752 | 0 | 24 / 83 (106) | 4 / 18 (20) | 3 / 6 (9) | 9 / 75 |

The first version of this table had 4723 accepted and 29 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English, so no segment was open before read 3.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers (`claude -p`) that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning, a prohibition or a refusal; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side (`climb`,
  `conventional`, `left`, `right`, `inside`, `outside`, `above`, `below`); a sign; a limit; a clamp, a jaw, a spindle, a
  rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3390 of the 5253 segments with words
  (278 of `docs/user-guide`, 3112 of `site/content`), in 42 parts of about 80, one reader for each part. Each reader had
  `rules.md` and a list of 20 returning errors, and wrote down the critical words of every segment in both languages; a
  script checked that no segment was left out. One part was read again, because its reader had left out one segment.
- **Test of the readers:** 35 faults (a lost "não" or "apenas", before/after, above/below, at least/at most, must/can and so
  on) were put by a script into a copy of 5 parts in which the readers had found nothing. New readers found 34 of 35 and
  named nothing else. Missed: a lost "apenas" in "names that differ only by case". These faults are plainer than some real ones.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 4 | 9 | 12 |
| Same faults in other segments, found by a search after the read | 1 | 18 | 19 |
| The changed segments, read again by one more reader | 0 | 1 | 1 |
| Same fault as that one in other segments | 0 | 8 | 8 |

Each correction was compared with the English before it was applied; some got other words than the reader proposed. All went
through `plan` and `apply`; none was refused. Class A is not above 10 (6 when the same fault gets the same class
everywhere), so there was no read 4.

- **A, "offsets" before a post:** the list of what a person must confirm had only *compensações*, which reads as tool offsets.
  Now the work offsets and the tool offsets. 1 segment, and 1 from the search.
- **A, "step budget"** (the STEP facet budget) was a limit of *passos* (steps). Now *facetas STEP*. 2 segments; the readers
  gave A once and B once.
- **A, stepover** as *penetração de trabalho*, which reads as a depth, in the refusal of a circular pocket. Now *passo lateral*.
- **A, an extension of one radius** "goes completely past" the stock edge. The English says that it clears the edge.
- **B, open cutoff** (wire EDM) as *corte de separação*, which is another cut on the same pages. Now *seccionamento*.
  1 segment, and 6 from the search.
- **B, spindle** as *árvore*, which also reads as the model tree ("part-in-spindle mode"). Now *fuso*, the glossary word.
  1 segment, and 4 from the search.
- **B, clearance as a height** ("clearance 25 above the stock top", "a microlift above clearance") without the word
  *altura*. 8 from the search.
- **B, flutes** as *canais*, the word for a groove in the part. Now *canelados*, the glossary word. 9 segments, after the last read.
- **B, single ones:** the parent folder as the destination folder; a machine-part collision narrowed to parts of the machine
  against each other; plunges across a groove as along it; "right-hand output" as an output on the right side; a left-hand
  cutter as a mill only.
- **Not applied, `72d5fb61f51c4646`:** the reader took "the machine's rotary axis through the work offset" as "by way of the
  work offset". CamCraft's changelog says that the line goes through the work offset origin, as the page has it.
- **Glossary:** the 8 violations of the first version are closed: 2 texts got the glossary word for toolpath, and the messages
  that stay in English declare another sense.

Not read a third time: the 1863 segments that the script did not list. The 9 segments with *canelados* were checked by
the tool, not by one more reader. This is not a native review.

**For the native reader and the glossary:**

- A triangle mesh is *grelha* (the glossary word, a grid) in 33 segments and *malha* in 10. The notes below say why
  *malha* is right; the glossary row is not changed here.
- Flute length is *comprimento da ranhura* (the glossary word), which can read as the length of a slot, beside *canelado* for a flute.
- Clearance height is *altura da distância de segurança*; the glossary has *altura de segurança*. The meaning is the same.
- Climb milling is *fresagem a puxar* (the glossary word) and once *fresamento concordante*. Stepover is *passo lateral*, and
  *largura de corte* in 4 segments.

## Glossary flags kept, with the reason

- `docs/user-guide` e56744d6c29ea158: 'Control' occurs only in the product name Agie Control, which stays as it is; 'comando' would translate a name. (other sense: control)
- `docs/user-guide` 0a6aaadf6b265acc: 'Contour' occurs only in the operation name Wire Contour, which stays in English; the CNC control is already 'comando'. (other sense: contour)
- `docs/user-guide` 5ae587d257605dcb: 'Contour' occurs only in the operation name Wire Contour, an app label that stays in English; the text has no contour as a shop term to translate. (other sense: contour)
- `site/content` f179920751f54150: The glossary word is wrong here: 'grelha' means a grid or grating in pt-PT, while a triangle surface mesh (STL/OBJ) is 'malha', which the text already uses for both mentions; the glossary row should be 'malha'. (other sense: mesh)
- `site/content` 6e3c905c9651ebfc: "Path check" is the check of a file path in the file system, not a toolpath; "caminho do ficheiro" is correct and "trajetória" would be wrong. (other sense: path)
- `site/content` a94770c81dca6459: The sense is the glossary meaning (triangle mesh), but the glossary word is wrong: "grelha" is a grid or grating in pt-PT, and a closed triangle mesh is "malha fechada". The glossary row should be corrected to "malha". (other sense: mesh)
- `site/content` f7e1e3069483f867: "Path" is the file path of a .cps post script, not a toolpath; "caminho de um ficheiro" is correct and "trajetória" would be wrong. (other sense: path)
- `site/content` edbd2b01c6add0bf: The datum here is a flat machined surface, so 'superfície de referência' is right; 'linha de referência' (a line) and 'ponto zero' (the zero point) would both be the wrong technical sense. (other sense: datum)
- `site/content` 6af3e681a9b8eb9f: 'Datum face' is a face of the part that locates it in the second setup, so 'face de referência' is right; 'linha de referência' (a line) and 'ponto zero' (the zero point) do not name a face. (other sense: datum)
- `site/content` 27c815ccd2ee916d: The glossary word means deep drilling with chip breaking. That is the wrong technical sense: peck here is drilling in steps with a retract to clear chips, and the segment names PECK and DEEP as two separate hole types. "furação por incrementos (peck)" says what the English says. (other sense: peck)
- `site/content` ddbe3116657b9a0b: The glossary word means deep drilling with chip breaking. That is the wrong technical sense: the English lists peck holes and deep holes as two separate types, and the glossary word would merge them and add chip breaking. "furação por incrementos (peck)" is correct. (other sense: peck)
- `site/content` fee08868596de756: peck: the glossary phrase means deep drilling with chip breaking only, but here the drill retracts part way or fully to clear chips, and 'pecks' are the single steps; 'furação com picadas' / 'picadas' covers both. (other sense: peck)
- `site/content` dcba215915e4322c: peck: the glossary phrase names only the chip-breaking cycle, but the segment covers both that and the full-retract cycle, and 'pecks' are the single steps; boring: 'torneamento interior' is internal turning on a lathe, but this is a boring cycle of the drill operation, so 'mandrilagem' is right. (other sense: peck, boring)
- `site/content` da2ebc93968269fa: "zero" is the quantity here (no remaining material, remaining stock counted as zero), not the reference point the program measures from; "ponto zero" would be wrong. (other sense: zero)
- `site/content` cc942d8b7b79fb31: The datum here is a physical feature of the part (a bored hole or a machined face), so "referência comum" is right; "linha de referência" would make it a line and "ponto zero" the work zero, both the wrong technical sense. (other sense: datum)
- `site/content` 8a78a5233b103c20: 'malha' is the correct pt-PT word for a triangle mesh (STL); the glossary word 'grelha' means a grid or grate, so it has the wrong technical sense for a holder body. (other sense: mesh)
- `site/content` e8ea866d679caef3: "air" here is empty space with no stock in the CamCraft model, not a feed move that cuts nothing; "corte em vazio" would be wrong because the tool really cuts the bar there, and "não há material, só ar" says the right thing. (other sense: air)
- `site/content` e27789487fefe1c6: "vacuum table" is a vacuum workholding device on a router, correctly "mesa de vácuo"; "mesa da máquina" would wrongly name the machine's own table. (other sense: table)
- `site/content` 0257e6653c8faf10: The glossary word 'grelha' means a grid; a triangle (STL) mesh is 'malha' in pt-PT, which the text already uses. (other sense: mesh)
- `site/content` cc125f624815d9ba: The glossary phrase means deep drilling with chip breaking: it would blur peck with the separate 'deep' cycle in this list, and peck here backs out to clear chips; 'furação intermitente (peck)' is right. (other sense: peck)
- `site/content` 1040ffea7141e5d8: "rotary table" is the rotary device added to the mill, correctly "mesa rotativa"; "mesa da máquina" would name the machine's own table, which is wrong here. (other sense: table)
- `site/content` d0ab420c2ab0b901: "Rotary" occurs only in the operation name "Rotary Flow", which stays in English; the turning A axis is already translated as "eixo A em rotação". (other sense: rotary)
- `site/content` f00a860c7febeef1: "This tilted-plane control" is an option in the CamCraft app, not the CNC control unit; "comando" would name the machine's control, so "opção" stands. (other sense: control)
- `site/content` b4a062bbf398fc17: "Drill" is the name of the CamCraft operation, glossed as "furação"; "broca" is only the cutting tool and would be wrong for an operation. (other sense: drill)
- `site/content` f89173813920858d: 'cut' occurs only inside the quoted program message ("never on a cut"), which must stay in English; the prose has no 'cut' to translate as 'corte'. (other sense: cut)
- `site/content` 83a40d10c8769246: 'tool' occurs only inside the quoted program message ("tilts the tool"), which must stay in English; the prose has no 'tool' to translate as 'ferramenta'. (other sense: tool)
- `site/content` e3b15c30ac57f2d6: "Contour" occurs only in the operation name Rotary Contour, which stays in English like Rotary Parallel; the text describes its passes as rings, not a profile wall cut with the tool side. (other sense: contour)
- `site/content` cc140053f71804bd: "a datum face" is a reference surface on the part, correctly "uma face de referência"; "linha de referência" is a line and "ponto zero" is the work zero point, so both glossary words have the wrong technical sense for a face. (other sense: datum)
- `site/content` d3b760683642ac49: "Rotary" is only part of the operation name Rotary Guided, which stays in English; stepdown is already "Profundidade de corte". (other sense: rotary)
- `site/content` 00d8683a8f0bb09f: "Rotary" is only part of the operation name Rotary Flow in the link text, which stays in English. (other sense: rotary)
- `site/content` e2525274ecc70619: All flagged words stand only inside quoted messages that the program prints, which stay in English; the only prose, "Common refusals", is translated. (other sense: ball-nose, tool, axis, part, flute, stepdown, setup)
- `site/content` 9766c860a61168d9: The glossary phrase means deep drilling with chip breaking; here peck is a separate cycle listed next to deep, and it backs out to clear chips, so the phrase would merge two cycles and name the wrong one. 'furação com avanço intermitente (peck)' is right. (other sense: peck)
- `site/content` 0c359ef074ba9030: Datum picks here are reference features on the model (a flat face, a straight edge chain, a vertex or bore), not a reference line or the zero point, so both glossary words are wrong; 'elementos de referência' is right. (other sense: datum)
- `site/content` 08c188a8c3426049: The glossary word 'grelha' means a grid or grating in pt-PT; the triangle surface (STL) of a body is 'malha', which the text already uses, so the glossary row is wrong here. (other sense: mesh)
- `site/content` 0cabc366e99e122f: "in equal parts" means equal portions of the remaining stock, not a workpiece; "em partes iguais" is correct and "peça" would be wrong. (other sense: part)
- `site/content` 8e7642fdc92e10a8: "Pocket" and "2D Pocket" are the names of app operations here, not the recess itself, so they stay in English. (other sense: pocket)
- `site/content` f70452e0366b6437: "2D or 3D Pocket" names the app operations, next to 2D Adaptive, not the recess itself, so it stays in English. (other sense: pocket)
- `site/content` f7dcbfba8e3cf529: "2D Chamfer" is the name of the operation in the app, which stays in English; the segment does not mention a chamfer as a feature. (other sense: chamfer)
- `site/content` 696f5ed22f4554a6: 'torneamento interior' is internal turning on a lathe (the workpiece turns); here a boring bar in the spindle bores a hole with a canned cycle, which is 'mandrilamento'. (other sense: boring)
- `site/content` 212a268b62787438: The glossary phrase means deep drilling with chip breaking; here Peck and Deep peck (full retract) are two separate cycles, and the phrase would call the plain Peck deep and the full-retract one chip-breaking. 'penetrações sucessivas' is right for both. (other sense: peck)
- `site/content` 9a914c516a415a2b: Here a peck is one single step, and the field is the depth of that step; the glossary phrase names a whole deep-drilling cycle and would read as the depth of the cycle. (other sense: peck)
- `site/content` bbf42e05fbc80368: The segment contrasts the chip-break peck (G73, to four diameters) with the full-retract peck (G83, deeper); the glossary phrase says 'deep' and 'chip breaking' together, so it mixes the two cycles. The text already says 'penetrações sucessivas (peck) com quebra de apara' for G73. (other sense: peck)
- `site/content` 385ae123edb933ef: Here the peck depth is the depth of one step of a tap in a tapping cycle; the glossary phrase names a deep-drilling cycle, and nothing is drilled here. (other sense: peck)
- `site/content` a18356b442f1c8ce: Here 'peck' is the value for the depth of one step, and 'pecks' are the single steps; the glossary phrase names a whole deep-drilling cycle with chip breaking. (other sense: peck)
- `site/content` a6e2df2831990038: 'boring' is in the quoted program message, which stays in English; the G86 cycle uses a rotating boring bar, so 'mandrilamento' is right and 'torneamento interior' (internal turning on a lathe) is wrong. (other sense: boring)
- `site/content` c0d12a1be36ccd70: A Drill boring cycle uses a boring bar in the spindle on a mill, which is 'mandrilamento'; 'torneamento interior' is internal turning on a lathe. (other sense: boring)
- `site/content` 723ee65a934a9086: The message is from the milling Bore operation (an end mill opens the hole); 'torneamento interior' is internal turning on a lathe and would be wrong. The quoted message stays in English with 'mandrilamento' in the gloss. (other sense: boring)
- `site/content` 87ae94944d858cf1: "Part" occurs only inside the app field label Bottom of Part Z, which stays in English; the sentence has no other "part" to translate as peça. (other sense: part)
- `site/content` 615710fcae0dfe08: All flagged terms stand only inside quoted messages that the program prints, which stay in English; also, 'pattern' is a toolpath strategy (not copies of a feature), 'cuts' is a verb, and 'boundary' is the open edge of the model (not a curve that limits the toolpath). (other sense: pattern, cut, boundary, ball-nose, tool, stepdown, surface, finishing, floor)
- `site/content` 0d483fce34f3f97f: Glossary word has the wrong technical sense: 'grelha' is a grid or grating in pt-PT, while a triangle surface mesh (STL) is 'malha', which the text already uses correctly ('fidelidade da malha'); the glossary row should be changed to 'malha'. (other sense: mesh)
- `site/content` c93af461c728e3aa: Here 'section' is the electrode body's cross-sectional shape, not a section view on a drawing; 'secção transversal' is the correct pt-PT term, and 'corte' would read as a cut or the cutting operation. (other sense: section)
- `site/content` acd14d30a4b16908: "Profile" occurs only in the operation name "Laser Profile", an app name that stays in English. (other sense: profile)
- `site/content` d9c4dc551af584f2: "Profile" occurs only in the operation and page name "Waterjet Profile" (link text), an app name that stays in English. (other sense: profile)
- `site/content` 853c821ca8d15037: "profile" occurs only in "laser profile:", the operation name that prefixes the quoted program messages; printed text stays in English, and the Portuguese glosses give the message after the prefix. (other sense: profile)
- `site/content` 5b139e02df4f3f47: 'travels in air' means the Z move runs clear of the material, not an air cut at feed; 'fora do material' says this, and 'corte em vazio' would wrongly make it a cutting pass. (other sense: air)
- `site/content` f5eed098e6576b1d: 'Part' is the name of the parting-off operation (Separação), not a workpiece; 'cuts' is a verb inside the quoted program message, which stays in English. (other sense: part, cut)
- `site/content` c52e74bf06f6b4ec: 'part' is the verb here (to part off, cut the piece from the bar), not the noun for a finished piece; 'separar' gives that sense. (other sense: part)
- `site/content` 0a1be068cc703068: The link text is the folder path of a catalog example (turning/contour-finishes), a name that must stay as it is. (other sense: turning, contour)
- `site/content` 171dfd842f281b3f: The link text is the folder path of a catalog example (turning/taper-finish), a name that must stay as it is. (other sense: turning, taper)
- `site/content` 443c3faebffcbfba: The link text is the folder path of a catalog example (turning/bushing), a name that must stay as it is. (other sense: turning)
- `site/content` 6363a8b3cc487e32: 'Profile' is part of the operation name Waterjet Profile, which stays in English as in the app. (other sense: profile)
- `site/content` 98dd9bbfb57ed41b: Q peck is the depth increment of each peck (a parameter value), not the drilling cycle; the glossary phrase names a deep-drilling cycle with chip breaking, so it would be wrong as the meaning of Q. 'incremento de penetração (peck)' is correct. (other sense: peck)
- `site/content` 933d984cf630f6be: Here 'peck' is a numeric field, the depth increment of each peck in mm; the glossary phrase names a whole chip-breaking deep-drilling cycle, which cannot be a value in mm. (other sense: peck)
- `site/content` 63558435973c3763: Fine boring here is the G76 cycle with a rotating spindle, oriented stop and lateral shift; 'torneamento interior' is internal turning on a lathe, the wrong process. Note: 'mandrilamento' is the pt-BR form, Portugal more often says 'mandrilagem'; left as is to stay consistent with the other segments (other sense: boring)
- `site/content` b298e6ef245cc08e: "Rotary Parallel" is the name of a CamCraft operation, like "Rotary Guided" in the message, so it stays in English. (other sense: rotary)
- `site/content` 218faa325b566578: "Rotary Parallel" is the name of a CamCraft operation, like "Rotary Guided" in the message, so it stays in English. (other sense: rotary)
- `site/content` 48f77b9eec6d3fb5: The English means a triangle mesh (STL), and the pt-PT word for that is "malha", already used here; the glossary word "grelha" means a grid or grating, so it has the wrong technical sense and the glossary row should be corrected. (other sense: mesh)
- `site/content` b88ddbaec3b11ced: 'cutting part' is a portion of the tool ('parte de corte'), not a workpiece, so 'peça' would be wrong; 'taper (chamfer) mill' is the name of a cutter type, correctly the adjective 'fresa cónica', not the noun for a taper or a spindle cone. (other sense: part, taper)
- `site/content` 75bc7641b5700c52: 'fit' is a verb here (the body is not suitable or does not match), not the noun for the tightness of mating parts or a curve/view fit; 'ajuste' would suggest a tolerance fit or an adjustment. (other sense: fit)
- `site/content` 9a206ce278cd2b13: 'mesh' is the triangle mesh of an STL-type file, which is 'malha' in European Portuguese; the glossary word 'grelha' means a grid, so it has the wrong technical sense and 'ficheiro de malha' stands. (other sense: mesh)
- `site/content` 91d701a2e5ab766d: "vacuum table" is a workholding device, correctly "mesa de vácuo"; "mesa da máquina" is the machine's own table, and would wrongly say that CamCraft has no machine table model. (other sense: table)
- `site/content` 2a42cfaaaad54f5a: "plate" here is the fixture plate that the part lies on ("placa de fixação"), not flat stock or a flat part; "chapa grossa" would name the raw material. (other sense: plate)
- `site/content` 8d486443e7f4201d: "malha" is the usual pt-PT word for a triangle mesh (STL); the glossary word "grelha" means a grid or grating, so it has the wrong technical sense. The glossary row should be corrected to "malha". (other sense: mesh)
- `site/content` 2d25813de918aa04: "malha" is the usual pt-PT word for a triangle mesh (STL); the glossary word "grelha" means a grid or grating, so "repare a grelha" would mislead. The glossary row should be corrected to "malha". (other sense: mesh)
- `site/content` 41fca171d8c727fe: "tool" stands only inside the quoted program message, which stays in English; "toolpath" has its own glossary word. New after read 3. (other sense: tool)
- `site/content` 6a1e2882052e2b99: "tool" stands only in the app label Entered tool, which stays in English; "toolpaths" has its own glossary word. New after read 3. (other sense: tool)
- `site/content` 59b618fed81d4535: "cut" stands only in the product name Berco Cut; an open cutoff is "seccionamento aberto". New after read 3. (other sense: cut)
- `site/content` 6e075a15e660a388: "cut" stands only in the product name Cobra Cut; an open cutoff is "seccionamento aberto". New after read 3. (other sense: cut)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 632 uses, 505 ok, 127 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8344 uses, 7110 ok, 1234 other sense, 0 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 430 | 3860778 | 4274249 | 952609 | 25.40 | 91 |
| glossary | 44 | 176 | 269829 | 603442 | 27005 | 2.82 | 8 |
| read1 | 102 | 410 | 2453129 | 3136782 | 159938 | 23.45 | 28 |
| read2 | 102 | 408 | 2380982 | 3093589 | 120398 | 22.08 | 27 |
| retry | 7 | 28 | 60027 | 117007 | 4949 | 0.30 | 1 |
| read 3 (44 of its 45 calls) | 44 | 88 | 1010577 | 213261 | 329479 | 14.72 | 36 |
| read 3, test of the readers | 5 | 10 | 118859 | 14475 | 41013 | 1.77 | 4 |
| read 3, the changed segments again | 1 | 2 | 19579 | 2895 | 4795 | 0.25 | 1 |

Wall time without read 3: 2026-12-23 13:59 PST to 2026-12-23 14:46 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `7b82217c0d` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 181 segments that were
new or changed (179 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 37 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 181 segments | 0 / 7 / 1 / 0 |
| 3, 37 safety paragraphs | 0 / 1 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class B:

- `54bd2f2c`: "arranca o próprio fuso" said the cycle starts the spindle itself (object); the English says the cycle itself starts it.
- `23b285a1`: "peça rodada em torno de Y" reads as a part re-oriented about Y; the meaning is a part that rotates about Y (same for X).
- `5b4707d5`: Lead angle of the mill was the tool tilt term "ângulo de antecipação"; and "takes one row" was attached to the flat, not the face.
- `79002156`: "face plana inferior" reads as the underside of the part; the English means a flat face at a lower level.
- `de731ded`: Flatter wall was "menos inclinada", which can read as nearer to vertical; now "menos íngreme", the counterpart of "mais íngremes".
- `5fe489ae`: Field engine was "motor de campo", which reads as an electric field motor; now the height-field simulation engine.
- `48cae51c`: "mova-a para lá" told the reader to move the stock; the English moves the fixture.
- `03dc75ef`: ", ou uma broca pontiaguda" could read as one more refused case; the English accepts a pointed drill.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 634 uses, 507 ok, 127 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8548 uses, 7278 ok, 1270 other sense, 0 violations.
- Violations in the segments of this run: 0.

Open for a native reader: *Grelha* is the mesh and the stock grid. *Viewport* and *loop* are in English in one segment.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/pt-PT.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/pt-PT.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: aligned masculine article "O CamCraft" / "o Wire Contour" with the surrounding paragraphs.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 641 uses, 512 ok, 129 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
