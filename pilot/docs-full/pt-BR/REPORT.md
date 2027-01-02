<!-- provenance: report of the full docs translation run (xlate-pt-BR-job); made by the driver, our own text. -->
# CamCraft docs in Brazilian Portuguese (pt-BR): full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `c39e07785e`, `docs/user-guide` and `site/content`. The first run used `8384d13d6b`;
  the second run used `c39e07785e`. It is at the end of this page.
- Memory: `pilot/docs-full/memory/pt-BR` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/pt-BR/user-guide` and `pilot/docs-full/pt-BR/site` (`build --target labs`).
- Tag: the tool and the glossary name this language `pt`, so the page folders inside `pilot/docs-full/pt-BR/` are `pt/`; the memory is `pilot/docs-full/memory/pt-BR`.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: a third meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" below). Then `build` and `check` again.

Read 2 made 10 class A corrections in 5054 warning segments (0.20 in 100). By the rule of the run (more than 1 in 100) a third read was not needed; it was done all the same.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 527 | 527 | 0 | 1 / 11 (12) | 1 / 2 (3) | 0 / 14 (14) | 2 / 12 |
| site/content | 4670 | 4670 | 0 (26 after the first round) | 30 / 64 (92) | 9 / 30 (38) | 0 / 62 (61) | 14 / 96 |

No segment is open. The first version of this table had 4644 accepted and 26 still refused for `site/content`; at that
commit `status` already gave 0 segments to translate and `build` left 0 in English: the refused ones had been answered
later in the run. `status` gives 0 after read 3 too. The segments whose text is still the same as the English are names of
products, options and operations, and messages that the program prints.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, `only`, `not`, `never`,
  `must`, an order word, an axis, a direction, a side (`climb`, `conventional`, `left`, `right`, `inside`, `outside`), a
  sign, a limit, a clamp, a spindle, a rapid, a retract, a collision or a gouge. That is 3486 of the 5227 segments with words
  (292 of the user guide, 3194 of the site), in 44 parts of about 80, one reader for each part, with `rules.md` and a list of
  20 errors that came back. For each segment the reader wrote down the English words that carry the instruction and the
  Portuguese words for them; a script checked that no segment was left out.
- **Test of the readers:** a script put 132 faults (a lost "não" or "somente", before/after, above/below, at least/at most,
  deve/pode, inside/outside and so on; 3 in each part) into the readers' copies. The readers found 127. Of the 5 that they
  missed, 4 had lost "somente" or "apenas" and 1 had lost "não". So a script also looked in all 5227 segments for `only`,
  `not`, `never`, `must`, `unless`, `until`, `before`, `after`, `at least`, `at most` and the side words with no Portuguese
  word for them; it found no lost word. The true text of the 132 segments was read in 2 more parts.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers (different segments) | 0 | 76 | 75 |
| Same faults in other segments, and the terms of the PR review, found by a search | 0 | 52 | 52 |
| Second look by fresh readers at the 127 changed segments | 0 | 2 | 2 |

Each correction was compared with the English before it was applied, and some got other words than the reader proposed. All
went through `plan` and `apply`. The readers also gave class A to 6 segments, each time for the fault that the script had
planted there; the true text of these 6 had only a class B fault. Class A is not above 10, so there was no read 4.
The 2 segments of the second look and 1 glossary word (`4a211dffd50d9858`) were changed after it and not read again.

What was wrong:

- **The table of an A or B axis** was *mesa da máquina*, which does not turn. Now *mesa rotativa*.
- **Lead angle** was *ângulo de avanço*, which reads as the feed, *ângulo de ataque* or *antecipação*. Now *ângulo de
  antecipação* everywhere, the word that the table of parameters had for **Tool lead angle**.
- **The program's setup** was *fixação da peça* (workholding). Now *preparação*.
- **Peck drilling** was *perfuração profunda com quebra de cavacos*, another cycle. Now *furação intermitente (pica-pau)*.
- **Gouge** was *sobrecorte*, which is the wanted Overcut, or *corte indevido*. Now *invasão*.
- **The Drill operation** was *broca*, the tool. Now *furação* or *Drill*.
- **Clearance as a height or plane** was a distance in 6 segments. Now *plano*, *Z* or *altura de segurança*.
- **Single ones:** air as a place was an air cut (`c39cab9d39277395`); material left after a cut was *sobremetal*; the stock to
  leave was *matéria-prima* (`7ca2575eaa070f3a`); "wrapped A" was *A envolvido*; the Browser panel read as a web browser;
  two explanations in brackets that the English does not have.
- **From the PR review:** a mesh as *grelha* (now *malha*), a tab of the app as *guia* (now *aba*), *sobre-metal* (now
  *sobremetal*), Slot Undercut with two names, and the two references of the Agie page that did not agree with their
  headings. These were the 2 page errors.

Not taken: `d93f182104832804` ("Hop below clearance"): the reader added a height that the English does not name.

**Still open for the native reader.** Operation names are in English in some segments and in Portuguese in others. Stock is
*matéria-prima* and *material bruto*, a shank is *haste* and *encabadouro*. *Ângulo de antecipação* for the lead angle is
uniform now, but whether a Brazilian shop says so is a question for a native reader. Not read a third time: the 1741
segments that the script did not list. This is not a native review.

**To build again:** the tool names the language `pt`, so copy the memory folder `pt-BR` to a folder `pt` first and give
its parent as `--memory`.

## Glossary flags kept, with the reason

- `docs/user-guide` 7197d47d8ea5ce99: Wire EDM here is the process that names the workspace, correctly 'eletroerosão a fio'; the glossary word 'máquina de eletroerosão a fio' means the machine, which is the wrong sense. (other sense: wire EDM)
- `docs/user-guide` e56744d6c29ea158: 'Agie Control' is a product name and stays in English; no other 'control' occurs in the segment. (other sense: control)
- `docs/user-guide` 0a6aaadf6b265acc: 'Wire Contour' is the name of a CamCraft operation and stays in English; no other 'contour' occurs in the segment. (other sense: contour)
- `docs/user-guide` 5ae587d257605dcb: 'Wire Contour' is the name of a CamCraft operation and stays in English; no other 'contour' occurs in the segment. (other sense: contour)
- `docs/user-guide` 8a137c394591fa81: "zero" here is the 0 degree position of the rotary axes A and B, not the reference point the program measures from; "ponto zero" would wrongly suggest a workpiece datum, and "de volta a zero" is correct. (other sense: zero)
- `site/content` 78c70ae4521ea8d6: toolpath: regional: pt-BR. Brazilian shops and CAM software say 'trajetória de ferramenta'; 'utensílio' is not used in Brazil for a cutting tool (it means a household utensil), so the glossary word would be wrong here. (other sense: toolpath)
- `site/content` ca308e0f3f1de122: "zero" here is the numeric value of the rpm (rpm must be 0), not the reference point the program measures from; "ponto zero" would be wrong. (other sense: zero)
- `site/content` 0a44881de2e01792: "rpm zero" is the numeric value of the spindle speed (0 rpm), not the reference point the program measures from; "ponto zero" would be wrong. (other sense: zero)
- `site/content` 8e7dfc6fbaee0390: "not part of the Classic control generation" means not belonging to it, not a workpiece; "não fazem parte da" is correct and "peça" would be wrong. (other sense: part)
- `site/content` 788eb2f188275f27: "Feeds" is the name of a tab in the app, and app labels stay in English; the text does not speak of the feed rate itself. (other sense: feed)
- `site/content` edf807adb58b267e: The table here turns: it is the rotary table of the 4th axis that holds the chuck, so "mesa rotativa" is right; "mesa da máquina" is the machine table the work is mounted on, which on a 4-axis mill does not rotate. (other sense: table)
- `site/content` 4bab450789331e90: Control and Wear are option values of the app's compensation setting (like In computer), so they stay in English; the text already says the message names the refused type. (other sense: control: name of an option value in the app (compensation type Control), not the CNC control unit; 'comando' would read as compensation at the machine control, wear: name of an option value in the app (compensation type Wear), not the wear correction entered on the control)
- `site/content` cc125f624815d9ba: peck: wrong technical sense here. The glossary phrase means deep drilling with chip breaking, but this list has peck and deep as separate cycles, and peck backs out to clear chips, not only to break them. Also regional: pt-BR, Brazilian shops say 'furação', not 'perfuração'; 'furação intermitente (p (other sense: peck)
- `site/content` d0ab420c2ab0b901: "Rotary" occurs only in the operation name "Rotary Flow", which stays in English; the turning A axis is already translated as "eixo A em rotação". (other sense: rotary)
- `site/content` 7dfbdcf9778363dd: allowance here is the permitted margin of the field check, reduced by the mesh's excess coarseness, not material left on a surface; 'sobre-metal' would be the wrong technical sense, 'margem admissível' is right. (other sense: allowance)
- `site/content` 77aa7959328c82e7: 'A table' is a rotary table that turns about the A axis, not the machine's own table; 'mesa rotativa A' already uses the head word 'mesa', and 'mesa da máquina' would name the wrong thing. (other sense: table)
- `site/content` 3fac04d7bf001579: control is a UI control of the app (the Tilted plane group), not the CNC control unit; 'comando' would read as the machine control or a command, so 'controle na interface' stands. (other sense: control)
- `site/content` 71760ffbbecf36f5: face is the top surface of the stock ('face superior'), not the facing operation; 'faceamento' would be wrong here. (other sense: face)
- `site/content` b4a062bbf398fc17: Drill is the name of the CamCraft operation, kept in English with the gloss 'furação'; 'broca' is only the cutting tool and would be wrong here. (other sense: drill)
- `site/content` ada6d15f27aee4e7: The table here is a rotary A-axis or 4th-axis table ('mesa rotativa', 'mesa de 4º eixo'); 'mesa da máquina' is the machine's own main table, which is another part. (other sense: table)
- `site/content` 6d279a86c6c5e5e4: 'A table about X' is a rotary A-axis table ('mesa rotativa de eixo A'); 'mesa da máquina' would name the machine's own main table. (other sense: table)
- `site/content` 6752b33284e420c6: The table that is indexed about X is a rotary A-axis table ('mesa rotativa de eixo A'); 'mesa da máquina' would name the machine's own main table, which does not index. (other sense: table)
- `site/content` af75a4b9074a10d1: 'An A table about X' is a rotary A-axis table ('mesa rotativa de eixo A'); 'mesa da máquina' would name the machine's own main table, which does not index. (other sense: table)
- `site/content` 646bb1dd6b5c1727: "path" occurs only inside the quoted program message ("of the posed path"), which stays in English; the prose has no path to translate. (other sense: path)
- `site/content` f89173813920858d: "cut" occurs only inside the quoted program message ("never on a cut"), which stays in English; the prose has no cut to translate. (other sense: cut)
- `site/content` 83a40d10c8769246: "tool" occurs only inside the quoted program message ("tilts the tool"), which stays in English; the prose has no tool to translate. (other sense: tool)
- `site/content` 4670dddd059e7d4b: "Contour" occurs only in the operation names 2D Contour and 5-Axis Contour (the latter in a quoted program message), which stay in English. (other sense: contour)
- `site/content` dcaabc2dc3e9c61d: "face" here is a surface of the part (a face at the ball's equator, picked faces), not the facing operation that "faceamento" names; "face/faces" is the correct pt-BR word and is already used. (other sense: face)
- `site/content` 38d2d90d68e10b83: "Rotary" and "Contour" occur only in the operation names Rotary Parallel and Rotary Contour, inside messages the program prints in English; the names stay in English in the Portuguese gloss too. (other sense: rotary, contour)
- `site/content` cc140053f71804bd: datum: a 'datum face' is a physical reference surface of the part, 'face de referência' in Brazilian shop usage; 'linha de referência' is a line and 'ponto zero' is the work zero point, so both glossary words would be wrong for a face. (other sense: datum)
- `site/content` 9766c860a61168d9: regional: pt-BR; 'furação intermitente (pica-pau)' is the Brazilian shop term for peck drilling. The glossary phrase means deep drilling with chip breaking, which is the wrong cycle (peck backs out to clear chips) and would clash with 'deep' listed separately here. (other sense: peck)
- `site/content` c7a9ff00ae0db82c: 'sheet' here is a CAD sheet body (an open surface without thickness), not sheet metal stock or a drawing page, so 'chapa' would be wrong; 'corpo de superfície' is right. (other sense: sheet)
- `site/content` 08c188a8c3426049: "face" here is the bounded surface of the model that the user picks, correctly "face" in pt-BR; "faceamento" is the facing operation and would be wrong. (other sense: face)
- `site/content` 9d27c1ff73afba9f: Here 'lead' is the lead-in move of a 2D contour (translated 'aproximação') and the app option Lead, which stays in English; 'passo' / 'passo helicoidal' is the thread lead (axial advance per revolution), the wrong technical sense on this milling page. (other sense: lead)
- `site/content` b2688729327d177d: "Pocket" occurs only in "2D Pocket", the name of an operation in the app, which stays in English like "2D Adaptive" beside it. (other sense: pocket)
- `site/content` 6743a787b30e12c6: 'Drill' here is the drilling operation placed before the Slot in the setup, not the tool; 'broca' names only the tool, so 'operação de Furação' is right. (other sense: drill)
- `site/content` 846ecb0a3412f4c5: 'undercut' occurs only inside the quoted program message, which stays in English; it also names a cutter type (undercut cutter), while 'contradesmolde' is the mold geometry that traps a part. (other sense: undercut)
- `site/content` addabd4f0399b1e7: 'setup' occurs only inside the quoted program message, which stays in English; the prose around it has no 'setup' to translate. (other sense: setup)
- `site/content` 0b9fe0ce12b7bbc5: 'Drill' is the name of the operation, which stays in English, and 'drilled'/'to drill' are verbs (aberto, furar); 'broca' is the cutting tool and would be wrong here. (other sense: drill)
- `site/content` 87fc6b39835235a6: 'drill' is only a verb here (quoted message 'no holes to drill' = furar; 'not drilled' = não foi aberto); 'broca' is the cutting tool and does not fit. (other sense: drill)
- `site/content` c0d12a1be36ccd70: 'Drill' is the name of the operation whose boring cycle is meant (ciclo de mandrilamento de Drill), so it stays in English; 'broca' would wrongly name the cutting tool. (other sense: drill)
- `site/content` ef7b402e95e7c9b9: "3D Pocket" is the name of the CamCraft operation and stays in English; the segment does not mention a pocket as a shape. (other sense: pocket)
- `site/content` 9e149e04038ba048: "3D Pocket" is only the name of the operation here and stays in English, like 3D Finish and Deburr. (other sense: pocket)
- `site/content` 718381da37e1f5ff: "Offset rings" and "Offset shells" are names of app options and stay in English; the glossary word means tool length offset, which is the wrong sense for parallel rings. (other sense: offset)
- `site/content` 87ae94944d858cf1: "3D Pocket" is the operation name and "Bottom of Part Z" is the app field name; both stay in English, and neither word occurs outside these names. (other sense: pocket, part)
- `site/content` acd14d30a4b16908: "Laser Profile" is the name of the operation in the app and stays in English; no common noun "profile" in the segment. (other sense: profile)
- `site/content` 165a3e048abe2a24: "Laser Profile" is the name of the operation in the app and stays in English. (other sense: profile)
- `site/content` b460bbdfc979c324: "profile" occurs only inside a quoted program message, which stays in English. (other sense: profile)
- `site/content` d9c4dc551af584f2: "Waterjet Profile" is the name of the operation and its page and stays in English. (other sense: profile)
- `site/content` a5fa299ed5f65a73: "Plasma Profile" is the name of the operation and its page and stays in English. (other sense: profile)
- `site/content` 853c821ca8d15037: "laser profile:" is the operation name as a prefix inside quoted program messages, which stay in English. (other sense: profile)
- `site/content` 5697fe8bb7283602: "Plasma Profile" is the name of the operation in the app and stays in English. (other sense: profile)
- `site/content` 4831e0a629b2c417: "Plasma Profile" is the name of the operation, in the text and in the quoted program messages, and stays in English. (other sense: profile)
- `site/content` 749bfd7698ee75c2: "profile" occurs only inside a quoted program message, which stays in English. (other sense: profile)
- `site/content` 78567176cf274d26: The whole segment is a message in straight quotes that the program prints, so it stays in English; contour, kerf and part are literal message text here, not terms to translate. (other sense: contour, kerf, part)
- `site/content` 5350a94f7d258ee3: "probe" here is the probing action (how far the probing move searches), not the sensor; "distância da sonda/do apalpador" would read as the distance to or from the device. "apalpação" is the matching action noun of "apalpador". (other sense: probe)
- `site/content` b0741f5b2cf7f845: Same setting as the label "Distância de apalpação": the length of the probing search move, not the sensor; "distância da sonda/do apalpador" would read as a distance to or from the device. (other sense: probe)
- `site/content` 5b139e02df4f3f47: flank here is the side face of the grooving blade, not the clearance face behind a cutting edge; 'flanco' on a tool is read as the clearance face (as in 'desgaste de flanco'), so 'faces laterais da lâmina' is right. (other sense: flank)
- `site/content` f5eed098e6576b1d: cut occurs only as the verb 'cuts with a' inside the quoted program message, which stays in English; the glossary means the noun. (other sense: cut)
- `site/content` c3067368cc26d972: pattern: here it is the shape of the tool motion (one single ride), not copies of a feature in a row or circle; "padrão" would also read as "default". (other sense: pattern)
- `site/content` bcd9137df8421eac: flank: here it is the side face of the parting blade; "flanco" would read as the clearance face behind the cutting edge, so "face lateral da lâmina" is right. (other sense: flank)
- `site/content` 28f3ec060be600f3: toolpath: regional: pt-BR; Brazilian shops say "trajetória da ferramenta", "utensílio" is European Portuguese for a cutting tool. (other sense: toolpath)
- `site/content` 8b5a7778a31e4bd7: section: here it is the V-shaped profile that is revolved to model the thread, not a cut through a part on a drawing; "corte" would read as a machining cut. (other sense: section)
- `site/content` 1f18bfb4374ccab0: 'tool sheet' is a list of tool data (folha de ferramentas), not sheet metal stock or a drawing page, so 'chapa' would be wrong here. (other sense: sheet)
- `site/content` 98dd9bbfb57ed41b: peck: Q is the depth increment of one peck, not the drilling cycle that the glossary phrase names; 'quebra de cavacos' would also wrongly say chip breaking, and Brazilian shops say 'furação', not 'perfuração' (regional: pt-BR). (other sense: peck)
- `site/content` 481847bdfcbe02c3: lead: LEAD is the literal keyword of the thread record, like ANGLE and HAND, and must stay as the parser reads it; the English has no prose word 'lead' to translate. (other sense: lead)
- `site/content` 933d984cf630f6be: peck: 'peck mm' is the depth increment of one peck in mm, not the drilling cycle that the glossary phrase names; 'quebra de cavacos' would also wrongly say chip breaking, and Brazilian shops say 'furação', not 'perfuração' (regional: pt-BR). (other sense: peck)
- `site/content` 2adb86149f35a42d: Here 'pecks' are the single infeed steps of a tapping cycle; the glossary word names a deep-hole drilling cycle with chip breaking, which is wrong for a tap that backs out between steps. (other sense: peck)
- `site/content` 23e032b79f19a45d: Here 'peck' is the depth of one step of a tap (the Peck depth value); the glossary word names a deep-hole drilling cycle, and a tap does not drill. (other sense: peck)
- `site/content` 1adaeb58edbaaa07: 'Peck depth' is the depth of one infeed step, not the drilling cycle; with the glossary word it would read as the depth of the deep-hole drilling, that is the whole hole. (other sense: peck)
- `site/content` 34853e3f8ac403a2: "blocks" is a verb here (the finding prevents the post), correctly translated as "bloqueia"; the glossary noun "bloco" (a line of an NC program) does not fit. (other sense: block)
- `site/content` cf8bcf665ea92cdf: "Setup" here is the name of a ribbon group in the app, a screen label that stays in English; it does not mean a clamping of the work. (other sense: setup)
- `site/content` b88ddbaec3b11ced: "taper (chamfer) mill" is the name of a cutter type; the standard shop name is "fresa cônica", the adjective of the glossary word "cone"; the nouns "conicidade" and "cone" (amount of taper, spindle/holder cone, wire tilt) do not name this tool. (other sense: taper)
- `site/content` 5394f983c31bb89d: regional: pt-BR - mesh (STL triangle surface) is "malha" in Brazilian CAD/CAM usage; "grelha" is the European Portuguese word and reads as a grill or grate in Brazil. (other sense: mesh)
- `site/content` ddd1a197cbbc5645: "face" here is the machine surface the rotary is bolted to, correctly "face" in Portuguese; "faceamento" is the facing operation and would be wrong. (other sense: face)
- `docs/user-guide` ff68ce31c13bea25: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `docs/user-guide` 7ac364d711f0909c: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `docs/user-guide` c34b671e8f098525: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `docs/user-guide` 2ecd4e6451e0a9cb: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `docs/user-guide` a1e4c53dbf2fcac3: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `docs/user-guide` afc23801e6f72d92: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `docs/user-guide` abb60ef269c7d8e9: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `site/content` b4bdd31c7cf35052: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` 432fd8fdc3779530: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` 25bd01a5bd9d1b2a: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` 205845ad39e6503e: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` 27c815ccd2ee916d: peck drilling backs out to clear chips; the glossary phrase names deep drilling with chip breaking, another cycle, and Brazilian shops say 'furação'. (other sense: peck; read 3)
- `site/content` ddbe3116657b9a0b: peck drilling backs out to clear chips; the glossary phrase names deep drilling with chip breaking, another cycle, and Brazilian shops say 'furação'. (other sense: peck; read 3)
- `site/content` 88a0e8095d082f96: clearance here is a plane or a height, not a distance, so 'plano', 'Z' or 'altura de segurança' is right. (other sense: clearance; read 3)
- `site/content` fee08868596de756: peck drilling backs out to clear chips; the glossary phrase names deep drilling with chip breaking, another cycle, and Brazilian shops say 'furação'. (other sense: peck; read 3)
- `site/content` dcba215915e4322c: peck drilling backs out to clear chips; the glossary phrase names deep drilling with chip breaking, another cycle, and Brazilian shops say 'furação'. 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: peck, drill; read 3)
- `site/content` 9247485971a34f42: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` c39cab9d39277395: air is the place outside the stock, not a move that cuts nothing. (other sense: air; read 3)
- `site/content` 08a0052f709f5503: peck drilling backs out to clear chips; the glossary phrase names deep drilling with chip breaking, another cycle, and Brazilian shops say 'furação'. (other sense: peck; read 3)
- `site/content` ea89793c0a077b28: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `site/content` 3563a144edf01e0b: 'table-table' is the type of a kinematic with two rotary tables, 'mesa-mesa'; the machine's own table is not meant. (other sense: table; read 3)
- `site/content` f00a860c7febeef1: the table here is the rotary table of an A or B axis; 'mesa da máquina' names the machine's own table, which does not turn, so 'mesa rotativa' is right. (other sense: table; read 3)
- `site/content` af51598d694ffbdf: regional: pt-BR; a mesh is 'malha' in Brazil, 'grelha' reads as a grill. (other sense: mesh; read 3)
- `site/content` c12a7a1bac00303d: regional: pt-BR; a mesh is 'malha' in Brazil, 'grelha' reads as a grill. (other sense: mesh; read 3)
- `site/content` 813fcc361470c5a0: the lead-out leaves a spiral, not a contour, so 'saída' alone is right. (other sense: lead-out; read 3)
- `site/content` e199c01b4cdd3eec: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` 9766c860a61168d9: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` 01f5e2c01a9969a2: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` f7917fff48a3dc54: clearance here is a plane or a height, not a distance, so 'plano', 'Z' or 'altura de segurança' is right. (other sense: clearance; read 3)
- `site/content` a8bc44d8e7734de6: clearance here is a plane or a height, not a distance, so 'plano', 'Z' or 'altura de segurança' is right. (other sense: clearance; read 3)
- `site/content` 896f35fbd46d417b: clearance here is a plane or a height, not a distance, so 'plano', 'Z' or 'altura de segurança' is right. (other sense: clearance; read 3)
- `site/content` c495255aad64987f: clearance here is a plane or a height, not a distance, so 'plano', 'Z' or 'altura de segurança' is right. (other sense: clearance; read 3)
- `site/content` 75e51b9e1799d22e: clearance here is a plane or a height, not a distance, so 'plano', 'Z' or 'altura de segurança' is right. (other sense: clearance; read 3)
- `site/content` 68aaf4d0f831edc6: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)
- `site/content` 23e032b79f19a45d: 'Drill' is the operation (furação), not the cutting tool that 'broca' names. (other sense: drill; read 3)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 632 uses, 485 ok, 147 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8291 uses, 6619 ok, 1672 other sense, 0 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 100 | 430 | 3307884 | 3588797 | 1063615 | 24.23 | 97 |
| glossary | 47 | 188 | 248349 | 607290 | 24564 | 2.60 | 5 |
| read1 | 100 | 400 | 2316359 | 2954534 | 152365 | 22.17 | 25 |
| read2 | 100 | 400 | 2245398 | 2941892 | 119685 | 20.95 | 21 |
| retry | 77 | 318 | 799782 | 1404376 | 152158 | 4.86 | 16 |
| read3 | 48 | 96 | 1223964 | 90842 | 379462 | 17.40 | 44 |

Wall time without read 3: 2026-12-23 09:49 PST to 2026-12-23 10:51 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-25)

CamCraft's pages changed between `8384d13d6b` and `c39e07785e`. The run translated the 164 segments that were new or changed, with steps 1 to 5
above.
This section was the whole report for a time: the run had written it over the records above. They came back on 2026-12-25 (CamCraftLabs#1315),
and the segments of the run were compared with the decisions in them.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 0 class A in 164 warning segments (0.00 in 100).

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 2 | 2 | 0 | 0 / 0 (0) | 0 / 0 (0) | not run | 0 / 0 |
| site/content | 162 | 162 | 0 | 1 / 3 (4) | 0 / 2 (2) | not run | 1 / 7 |

### Compared with the decisions above (2026-12-25)

The comparison was a search for the words of the decisions and a look at each hit beside the English, by one Claude Opus agent; it was not
a new meaning read. Two of the 164 segments had lost a decision:

- **Tool lead angle** (`413ecf4c`): *ângulo de ataque*, now *ângulo de antecipação*.
- **Setup** (`900ff88b`): *fixação da peça*, which is the workholding, now *preparação*.

The corrected segments went through the tool's text checks, then `build` and `check`: 0 page errors, 0 segments missing.

### Glossary flags kept, with the reason

- `site/content` c2c8f0ebf34e30a2: peck: here it is one single step of any canned drilling cycle; the glossary phrase names a whole operation (deep drilling with chip breaking), so 'through each peck' would become 'through each deep drilling' and be limited to chip-break cycles. 'avanço parcial (peck)' says the step correctly. (other sense: peck)
- `site/content` d3423c63f5d71f87: "Drill" here is the name of the app's axial drilling operation, not the cutting tool; "broca" means only the tool, so "operação Drill" / "furação axial" is correct. (other sense: drill)
- `site/content` 562e2eecf1c172bf: control: view controls are app buttons, not the CNC control unit (comando); toolpath: regional: pt-BR, Brazil says 'trajetória da ferramenta', 'utensílio' is European Portuguese. (other sense: control, toolpath)
- `site/content` 431198094b55e5aa: toolpath: regional: pt-BR, Brazil says 'trajetória da ferramenta', 'utensílio' is European Portuguese. (other sense: toolpath)
- `site/content` fc525398b4161e0e: toolpath: regional: pt-BR, Brazil says 'trajetória da ferramenta', 'utensílio' is European Portuguese. (other sense: toolpath)
- `site/content` a3392a6353cc5082: mesh: regional: pt-BR, Brazil says 'malha' for an STL mesh, 'grelha' is European Portuguese; weld: a verb for merging mesh vertices ('solda vértices'), not a metal joint (soldadura). (other sense: mesh, weld)
- `site/content` afe5d654f83ad546: "plate" here is the fixture base plate that holds pins, bolts and nuts, not flat stock or a flat part; "chapa grossa" (thick sheet stock) would be the wrong sense, and "placa de base da fixação" is correct. (other sense: plate)

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 634 uses, 487 ok, 147 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8510 uses, 6795 ok, 1715 other sense, 0 violations.

### Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 8 | 34 | 254856 | 259557 | 63648 | 1.68 | 6 |
| glossary | 5 | 20 | 33394 | 70962 | 3326 | 0.35 | 0 |
| read1 | 8 | 32 | 172562 | 210100 | 10327 | 1.63 | 2 |
| read2 | 8 | 32 | 162922 | 218813 | 9486 | 1.54 | 2 |
| retry | 5 | 20 | 63098 | 95319 | 11994 | 0.38 | 1 |

Wall time: 2026-12-25 07:39 PST to 2026-12-25 07:44 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Third run (2026-12-28)

CamCraft's pages changed between `c39e07785e` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 47 segments that were
new or changed (46 of `site/content`, 1 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 13 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 47 segments | 0 / 2 / 3 / 0 |
| 3, 13 safety paragraphs | 1 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class A:

- `fab886fe`: "é removida pelo corte" can read as where the cut will remove stock; the fixture must stand where the stock is already cut away.

Class B:

- `5110f30f`: "still in solid" was "em sólido", which reads as a CAD solid; it means uncut material.
- `beba03a2`: "speed" was bare "velocidade", which can read as cutting speed; it is the spindle speed.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 634 uses, 487 ok, 147 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8549 uses, 6829 ok, 1716 other sense, 4 violations.
- Violations in the segments of this run: 4 ("vise" 2, "toolpath" 1, "mesh" 1). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

Open for a native reader: *Retido* for a held post; *bloqueado* would be clearer. *Canelado* and *encabadouro* (glossary) stand beside *canal* and *haste* of the older pages. The glossary row *torno para máquinas* for vise can read as a lathe.

This is not a native review. Tokens and time were not recorded.

## Fourth run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/pt-BR.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/pt-BR.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: aligned masculine article "O CamCraft" / "o Wire Contour" with the surrounding paragraphs.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 641 uses, 490 ok, 151 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
