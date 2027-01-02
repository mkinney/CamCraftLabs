<!-- provenance: report of the full docs translation run (xlate-it-job); made by the driver, our own text. -->
# CamCraft docs in Italian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `97e7fdadf5`, `docs/user-guide` and `site/content`. The first run used `8384d13d6b`;
  the second run used `97e7fdadf5`. It is at the end of this page.
- Memory: `pilot/docs-full/memory/it` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/it/user-guide` and `pilot/docs-full/it/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third read of the segments that hold an instruction or a limit, and a fourth read of every segment on the pages where it found a class A error: see "Read 3" and "Read 4".

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Read 4: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|---|
| docs/user-guide | 527 | 527 | 0 | 6 / 4 (10) | 0 / 1 (1) | 3 / 4 (7) | 0 / 4 (4) | 0 / 6 |
| site/content | 4670 | 4670 | 0 | 44 / 121 (165) | 13 / 18 (31) | 47 / 114 (158) | 12 / 47 (58) | 15 / 101 |

The first version of this report counted 26 segments of `site/content` as still refused. `status` finds 0 segments to translate in both parts, before and after reads 3 and 4, and no page has a segment left in English.

## Read 3

**What was read.** A script chose every segment whose English holds a warning, a prohibition, "only", "not", "never", "must", an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision: 3408 of the 5227 different segments (286 user guide, 3122 website), in 43 parts of about 80. Fresh Claude Opus readers, with the translator rules and a list of 24 errors that came back in the other languages, compared each with the English for changed meaning only.

**Two passes.** In the first pass each part had 4 planted errors (a lost "not", a changed side or limit and the like): the readers found 167 of 172. But many readers stopped after about 4 findings, so the planted errors hid real ones. All 43 parts were then read again with the true text, and the readers were asked to name doubts too. The counts below are both passes together, without the planted errors.

| Part | Named: A / B | Applied: A / B | Same errors found by search in other segments |
|---|---|---|---:|
| docs/user-guide | 3 / 4 | 3 / 4 | 2 |
| site/content | 47 / 114 | 46 / 112 | 115 |

Each correction was checked before it was applied, and some have other words than the reader proposed. What was wrong, in groups:

- The clearance height was "distanza di sicurezza", a gap. It is now "altezza / piano / raggio di sicurezza".
- The chuck was only "mandrino", which is also the spindle, beside rpm limits. It is now "mandrino autocentrante".
- The exit point was "punto di estrazione" (now "uscita"); a captured punch was "acquisito" (now "trattenuto"); a collet was "bussola di chiusura" (now "pinza").
- Peck drilling had the name of one control cycle, "foratura profonda universale". It is now "foratura a tratti (peck)".
- The Drill operation was named as the drill bit; rotary operation names were in Italian although the app shows them in English.
- The STEP import budget was a "budget di passi"; the machine check read as the machine's control; a boundary was a "limitazione"; an edge break was a "rottura".

**Not applied.** `ccd0ce8c45eb86b3`: the English can be read both ways. `2660aead6476bbfe`: "router" is the word of the whole guide; a question for the native reader. `738ce2be64b73f2a`: the text has the glossary word for the corner radius.

## Read 4

Read 3 has 50 of class A, more than 10. So new readers read every segment, chosen by the script or not, of the 24 pages with a class A error, and the segments that read 3 changed on other pages: 2657 segments (161 user guide, 2496 website) in 33 parts, with no planted errors.

| Part | Named: A / B | Applied: A / B | Same errors found by search in other segments |
|---|---|---|---:|
| docs/user-guide | 0 / 4 | 0 / 4 | 2 |
| site/content | 12 / 47 | 11 / 47 | 25 |

**Read 4 still named 12 of class A, and there was no fifth read.** The readers marked most of them as a doubt: the text can be misread. The clearest error was `941f496d21483923`: "a 4-axis wire cut requires tabs" stood where the English names a refused request for tabs. Others: default heights that read as "above the model top", tool flutes named as slots, thread lead named as pitch. In class B: spring passes named as rest passes, and a "source" that read as the zero point.

**Not applied.** `31735ad502e81d7f` ("a vertical milling rapid"): read 4 asks for the opposite of what read 3 asked for. The English can be read both ways, and so can the text that stands.

**After the review of the pull request.** 33 more segments changed: "gouge" had six words and now has one, "sovrataglio", the word of the guide's own glossary page; the small plate of the SolidCraft example is "piastra".

**Open for the native reader.**

- 1084 segments had neither read 3 nor read 4.
- "Work offset" is "origine pezzo" in some segments and "spostamento origine" in others; links to the posting page have several names. The form of address changes between pages.
- Turning, 2D and 5-axis operation names are often in Italian although the app shows them in English.

## Glossary flags kept, with the reason

Reads 3 and 4 and the review declared another sense in more segments, for the words named above (clearance, chuck, exit, peck, drill, boundary, plate and a few single ones). They are in the memory (`other_sense`), not in this list.

- `docs/user-guide` e56744d6c29ea158: The text already uses "assi", the correct plural of the glossary word "asse", for both "axis-aligned" and "axis travel"; the checker missed the inflection.
- `docs/user-guide` 0a6aaadf6b265acc: "Contour" occurs only in "Wire Contour", the name of an app operation, which stays in English. (other sense: contour)
- `docs/user-guide` 5ae587d257605dcb: "Contour" occurs only in "Wire Contour condition field", where Wire Contour is the name of an app operation and stays in English. (other sense: contour)
- `docs/user-guide` 51cacb1080e91381: datum: the installed XY datum is the XY zero point (origin) of the setup on the wire EDM machine; the glossary word 'linea di riferimento' means a reference line, which is the wrong technical sense here, and 'riferimento XY (origine)' is correct. (other sense: datum)
- `docs/user-guide` 32bec2cd861f459a: The text already uses the glossary word: "degli assi" is the regular plural of "asse", which the checker missed; the sense (axis lines in the 3D view) fits.
- `docs/user-guide` 01c660d77a6e4e2a: "assi" in "terna di assi" is the regular plural of the glossary word "asse"; the checker missed the inflection.
- `site/content` 216cd7a41706e8f6: "tool arguments" are the arguments of an MCP software tool; "utensile" would mean a cutting tool. (other sense: tool)
- `site/content` 576f275d26e6988b: "tool call" is a call to an MCP software tool, not a cutting tool. (other sense: tool)
- `site/content` 32b21640c76aa82e: The panel shows the MCP software tool that the model asks to run, not a cutting tool. (other sense: tool)
- `site/content` 15c5a438d02ae5ee: Tool descriptions and tool results belong to the software tools of the AI model, not to cutting tools. (other sense: tool)
- `site/content` 075fb0df06338859: A model calls software tools; "utensile" would mean a cutting tool. (other sense: tool)
- `site/content` b232788c4d8832ef: "Model with tools" means software tool-calling support of an Ollama model, not cutting tools. (other sense: tool)
- `site/content` 02b8f2c4fdc50d33: "Tool replies" are the replies of software tools, not of cutting tools. (other sense: tool)
- `site/content` 3d643223decdc6bc: The refused tool is a software tool call of the AI model, not a cutting tool. (other sense: tool)
- `site/content` 49c21764313d8e3c: "Failed tool call" is a failed call to a software tool, not a cutting tool. (other sense: tool)
- `site/content` a8fbb2ed815d97f0: Read tools and the core tool set are MCP software tools, not cutting tools. (other sense: tool)
- `site/content` 49e126f0ea699ae3: The tool list is the list of MCP software tools of the server (tools/list), not of cutting tools. (other sense: tool)
- `site/content` 2174ef50d93bd6ae: The tools of the CamCraft server are MCP software tools, not cutting tools. (other sense: tool)
- `site/content` 3ddab3db3a62de14: The nonempty tool list is the list of MCP software tools, not of cutting tools. (other sense: tool)
- `site/content` e9f54129641aaee1: "MCP tool" is a software command (open_project), not a cutting tool. (other sense: tool)
- `site/content` 53e9aff845edf14d: The text already uses the glossary word: "assi" in "allineato agli assi" is the regular plural of "asse", which the checker missed.
- `site/content` 0f38be81ec87814d: Tool permissions are for MCP software tools in Claude Code; 'utensile' would mean a cutting tool, 'strumenti' is right. (other sense: tool)
- `site/content` befa9d9748b06f91: The CamCraft tools under Connectors are MCP software tools, not cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` 12c96c5863b121d6: The available tools listed by /mcp are software tools, not cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` d0a10f6037cad2cc: Tool approval is Cursor's approval of MCP software tool calls, not of cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` bf925374b8543b5e: The tool list is the MCP server's list of software tools, not a cutting tool list; 'strumenti' is right. (other sense: tool)
- `site/content` b5ef799d7c1f80e2: The missing tools are MCP software tools in the client, not cutting tools; 'strumento' is right. (other sense: tool)
- `site/content` c22345e75e0a9c17: The tool that refuses a file path is an MCP software tool, not a cutting tool; 'strumento' is right. (other sense: tool)
- `site/content` 3fda516a75113d16: The tool's restrictions are those of an MCP software tool such as open_project, not of a cutting tool; 'strumento' is right. (other sense: tool)
- `site/content` 28226bd9147ecda9: The tool list is what the MCP tools/list call returns: software tools, not cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` ea93d6a262ecb87a: Heading on the MCP page for its software tools, not cutting tools; 'Strumenti' is right. (other sense: tool)
- `site/content` f178e846f804b87f: The document tab tools and other MCP tools are software tools, not cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` 603ee349f7939bc2: The rename and delete tools are MCP software tools for shared geometries, not cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` 229c9b1b57abea3c: The core tool set is the set of MCP software tools sent to a local model, not a set of cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` 8a4a686e616cbdd3: The tool reference describes the MCP software tools, not cutting tools; 'strumenti' is right. (other sense: tool)
- `site/content` db06a443fae43de9: datum: here the project's work zero point, 'riferimento pezzo (origine)'; 'linea di riferimento' is a reference line, the wrong sense. entry/exit: wire EDM lead-in and lead-out paths, 'traiettorie di ingresso e di uscita'; 'inserimento' reads as inserting or threading the wire and 'estrazione' as pu (other sense: datum, entry, exit)
- `site/content` 6b347c80fb948c44: Already uses the glossary word: 'corsa degli assi' and 'assi rotativi' have 'assi', the regular plural of 'asse', which the checker missed.
- `site/content` 59b94d04b638a0a0: Already uses the glossary word: 'macchina a 3 assi' has 'assi', the regular plural of 'asse', which the checker missed; the other 'axis' words are in the names 'FluidNC 4-axis' and 'FluidNC A axis', which stay in English.
- `site/content` 15c4a1fabf3497d7: "Setups" occurs only as the name of the app page ("On the Setups page"), and page names stay in English; the segment does not use setup as a shop term. (other sense: setup)
- `site/content` df2998311c1c52c9: "axis rate" is already translated with the glossary word: "velocità dei suoi assi" uses "assi", the plural of "asse", which the checker missed; the other uses are in the product names grblHAL 3-axis and TinyG 3-axis, which stay in English.
- `site/content` edbd2b01c6add0bf: The datum here is a flat faced surface, not a line; 'linea di riferimento' (reference line) would be wrong, and 'riferimento piano' says 'flat datum' correctly. (other sense: datum)
- `site/content` 6af3e681a9b8eb9f: The datum here is a face of the part that locates it in the second setup, not a line; 'faccia di riferimento' is the correct term and 'linea di riferimento' would be wrong. (other sense: datum)
- `site/content` 38377212c241e4bf: The plate here is a small milled part 80 x 50 x 20 mm, not heavy sheet metal; 'lamiera grossa' names rolled plate stock, so 'piastra' is the correct word. (other sense: plate)
- `site/content` 604604e065dcc015: datum: here it is the stated position of the trunnion A pivot and the work offset set point, i.e. points and shifts, not a line; the glossary word 'linea di riferimento' (reference line) would be technically wrong, and 'riferimento' is correct. (other sense: datum)
- `site/content` 27c815ccd2ee916d: peck: 'foratura profonda universale' is the control's name for cycle 205 (universal pecking), but here 'peck' describes cycle G200 used with pecks, so the glossary word would name the wrong cycle; 'foratura a tratti' is the correct general term. (other sense: peck)
- `site/content` ddbe3116657b9a0b: datum: cycle 247 sets the workpiece zero (preset) on the control, which is 'origine', not a reference line on a drawing ('linea di riferimento'). peck: these holes post as explicit moves without a cycle, and 'foratura profonda universale' is the name of cycle 205 and would also blur peck with deep h (other sense: datum, peck)
- `site/content` 7aaf0eb7c6e9f89a: The text already uses the glossary word: 'assi' is the regular plural of 'asse' (assi inclinabili, posizioni degli assi, tre assi); the checker missed the inflection.
- `site/content` dc3e622965f0ecea: The text already uses the glossary word: 'corsa degli assi' has 'assi', the regular plural of 'asse'; the checker missed the inflection.
- `site/content` cc942d8b7b79fb31: The datum here is a bored hole or a machined face, not a line, so 'linea di riferimento' (reference line) would be technically wrong; 'riferimento comune' is the correct term for a shared datum feature. (other sense: datum)
- `site/content` 0b2b385154762855: "Conventional roughing" here means traditional roughing (offset rings or raster) as opposed to adaptive roughing, not the up-milling direction; "fresatura discorde" would be wrong. (other sense: conventional)
- `site/content` e8ea866d679caef3: "air" here is empty space where CamCraft sees no stock, not a tool feeding through empty space; "taglio a vuoto" would be the wrong sense, since the program really cuts the bar. (other sense: air)
- `site/content` cc125f624815d9ba: 'foratura profonda universale' is a control-specific cycle name and would be confused with the separate 'deep' option (foratura profonda) in the same list; 'foratura a tratti (peck)' says drilling in steps. (other sense: peck)
- `site/content` f2b4bd1ed5050751: 'lamiera' means sheet metal only; the English says a sheet part without naming a material, so the general word 'lastra' stands. (other sense: sheet)
- `site/content` 5454d1d121c85f09: The text already uses the glossary word: "assi" is the regular plural of "asse" ("degli assi", "assi rotativi", "assi del filo"); the checker missed the inflection.
- `site/content` d0ab420c2ab0b901: "Rotary" occurs only in the operation name Rotary Flow, which stays in English; "turning A axis" is correctly "asse A rotante". (other sense: rotary)
- `site/content` 7dfbdcf9778363dd: allowance here is the tolerance margin of the gouge check that a coarse mesh uses up, not material left on a surface; 'sovrametallo' would be wrong, 'margine ammesso dal controllo' is right (other sense: allowance)
- `site/content` 2edf0957d9b080ef: "B at zero" is the angle value 0 of the B axis, not the reference point the program measures from; "punto zero" would be wrong. (other sense: zero)
- `site/content` b4a062bbf398fc17: 'entry point' is the place where the hole opens on the surface, not the way the tool enters the material; 'punto di ingresso del foro' is right and 'inserimento' would be wrong. (other sense: entry)
- `site/content` dd92410f91d7e322: 'limiti degli assi' already uses 'assi', the correct plural of the glossary word 'asse'; the checker missed the inflection.
- `site/content` 78f168bd4d0d17b9: 'path' is the processing branch of the post (with or without TCP), which needs codes and refuses words, not a toolpath; 'traiettoria' would be wrong. (other sense: path)
- `site/content` 4b68ba432bf73d51: 'no-TCP path' of doosan-dnm.cps is the processing branch inside the post, not a toolpath; 'traiettoria' would be wrong. (other sense: path)
- `site/content` dcaabc2dc3e9c61d: "face" here is a bounded surface of the part (a face at the ball's equator, picked faces), correctly "faccia/facce"; the glossary word "fresatura a spianare" is only the facing operation and would be wrong. (other sense: face)
- `site/content` 975eab4b45b1c007: Here 'lead' is the tangential lead-in/lead-out move of a multi-axis operation, correctly 'attacco e uscita'; the glossary words 'passo' and 'passo elicoidale' mean thread or helix pitch and would be wrong. (other sense: lead)
- `site/content` cc140053f71804bd: datum: here it is a datum face, a surface of the part, so "faccia di riferimento" is correct; the glossary word "linea di riferimento" means a reference line and would be wrong for a face. (other sense: datum)
- `site/content` 9766c860a61168d9: 'foratura profonda universale' is the name of one Heidenhain cycle (205), not the general peck cycle, and next to 'foratura profonda' (deep) it would blur two separate cycles; 'foratura a tratti (peck)' says exactly drilling in steps. (other sense: peck)
- `site/content` 9d81b41f816ec6ed: Exit point is the picked position at a face corner where the facing path ends, not the exit move; 'punto di uscita' is the right term, while 'punto di estrazione' would read as a retract or pull-out point. (other sense: exit)
- `site/content` e1ea0bedaea71983: "exit" occurs only in "source start/exit picks", the points picked on the source geometry where the path starts and leaves; "estrazione" means pulling the tool out of the material and would be wrong here, so "punti di inizio/uscita" stands. (other sense: exit)
- `site/content` 591e6811f41c6f24: 'air' here is the space clear of the stock where the tool plunges and leads in, not an air cut (a feed pass that removes nothing); 'taglio a vuoto' would be the wrong sense, 'in aria' is right. (other sense: air)
- `site/content` b7afacb6ab3b4ed8: 'only part of a solid model's edge loop' means a portion of the loop (una parte), not a finished workpiece; 'pezzo' would be wrong. (other sense: part)
- `site/content` 0e2113782a3d0373: 'Drill' here names the drilling operation (foratura); 'punta da trapano' is only the drill bit, the wrong sense on an operations page. (other sense: drill)
- `site/content` 9a914c516a415a2b: 'Peck depth' is the depth of one peck step; 'foratura profonda universale' names a whole deep-drilling cycle, not the increment. (other sense: peck)
- `site/content` 385ae123edb933ef: 'peck depth' is the depth of one step of a chip-break tapping cycle; 'foratura profonda universale' is a deep-drilling cycle and would be wrong for a tap. (other sense: peck)
- `site/content` 0b9fe0ce12b7bbc5: "Drill" is the name of the CamCraft operation here and stays in English; the other uses are the verb "to drill" (forare, foratura), not the drill bit that "punta da trapano" names. (other sense: drill)
- `site/content` 723ee65a934a9086: "hole entry" is the mouth of the hole, the place where it opens (imbocco), not the way the tool enters the material, so "inserimento" would be wrong. (other sense: entry)
- `site/content` 9e149e04038ba048: 'Pocket' occurs only in the operation name '3D Pocket', an app name that stays in English; the text never speaks of a pocket as a feature. (other sense: pocket)
- `site/content` 197b4188d5adbc2c: 'operation' occurs only inside the quoted message that the program prints, which stays in English. (other sense: operation)
- `site/content` 718381da37e1f5ff: 'roughing' occurs only in the app option name 'Rest roughing', which stays in English like Offset rings and Offset shells. (other sense: roughing)
- `site/content` b30797e86b554c70: "3D Pocket" is the name of the operation in the app and stays in English; the segment has no pocket as a shape. (other sense: pocket)
- `site/content` 01f5e2c01a9969a2: "Drill" is the name of the operation, kept in English with the gloss "foratura"; "punta da trapano" is the tool and would be wrong here. (other sense: drill)
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the product name "Berco Cut" (an EDM wire), which stays in English; it is not a cutting action. (other sense: cut)
- `site/content` 274195dc5a3db251: "Datum" here is the job's origin/reference on the wire EDM control, not a line; "linea di riferimento" (reference line) would be wrong, "riferimento di origine" is right. (other sense: datum)
- `site/content` 37e2a3f938d702a5: The text already uses the glossary word: "nessuno dei due assi" has "assi", the regular plural of "asse"; the checker missed the inflection.
- `site/content` 4ee216b655c191de: The text already uses the glossary word: "allineati agli assi" has "assi", the correct plural of "asse", for "axis-aligned".
- `site/content` 64a7b94fa091bed5: "exit" is here part of the English row labels and a typed XY point where the orbit or side move ends, not the way a tool leaves the material; "estrazione" would read as withdrawing the electrode, so "punti di uscita" is right. (other sense: exit)
- `site/content` c2aa10aad283e55b: "Exit point" is the picked point on the plasma profile where the lead-out and torch off happen, so "punto di uscita" is correct; "estrazione" means pulling a tool out of the material, and a plasma torch has no tool in the cut to extract. (other sense: exit)
- `site/content` 78567176cf274d26: Literal message text that the program prints, in straight quotes: it stays in English so the reader can match it; contour, kerf and part have their normal glossary sense, so none is listed in other_sense.
- `site/content` 5350a94f7d258ee3: "Probe" here means the probing move (how far the search runs), not the sensor; "distanza di tastatura" says that, while "distanza del tastatore" would read as the distance to or of the device. (other sense: probe)
- `site/content` b0741f5b2cf7f845: "Probe distance" is the travel of the probing search, not the sensor; "distanza di tastatura" is right and matches the setting name, while "distanza del tastatore" would read as the distance to or of the device. (other sense: probe)
- `site/content` f5eed098e6576b1d: "cut" occurs only as the verb "cuts with a ..." inside the quoted program message, which must stay in English; there is no noun "cut" to translate as "taglio". (other sense: cut)
- `site/content` bcd9137df8421eac: flank here is the side face of the parting blade, not a tooth flank; 'fianco di dente' would be wrong and 'faccia laterale della lama' is correct. (other sense: flank)
- `site/content` 2747db1078ede722: flank here is the thread flank that the pass follows, not a gear or cutter tooth flank; 'fianco del filetto' is the correct Italian term. (other sense: flank)
- `site/content` a6b28efeb9f9fccf: flank here is the thread flank (flank angle, G76 flank infeed), not a gear or cutter tooth flank; 'fianco del filetto' is the correct Italian term. (other sense: flank)
- `site/content` c4ca0036c56756e1: The datum here is the work datum, a point (X Y Z in mm, by default on the C platter centre) that the blocks are written from; the glossary's "linea di riferimento" means a reference line, which is the wrong technical sense, and "punto di riferimento" is correct. (other sense: datum)
- `site/content` 98dd9bbfb57ed41b: Q peck is the depth increment per peck, a parameter value; 'foratura profonda universale' names a whole drilling cycle, so it would be wrong here. 'incremento di foratura (peck)' is correct. (other sense: peck)
- `site/content` fe0b3321e596a639: The text already uses the glossary word: 'assi' is the regular plural of 'asse' ('gli assi misurati'); the checker missed the inflection.
- `site/content` 933d984cf630f6be: 'peck mm' is the peck increment in mm, a parameter value; 'foratura profonda universale' names a whole drilling cycle, so it would be wrong here. 'incremento di foratura (peck) in mm' is correct. (other sense: peck)
- `site/content` 2adb86149f35a42d: peck: here it is one depth step of a tapping cycle; 'foratura profonda universale' names a deep-hole drilling cycle, which is wrong for a tap. (other sense: peck)
- `site/content` 23e032b79f19a45d: drill: here it is the Drill operation, running a tap cycle, not the drill bit 'punta da trapano'; peck: a depth step in tapping, not the drilling cycle 'foratura profonda universale'. (other sense: drill, peck)
- `site/content` 1adaeb58edbaaa07: peck: 'peck depth' is the depth of one step in the tapping cycle; 'foratura profonda universale' names a deep-hole drilling cycle, not a step. (other sense: peck)
- `site/content` 057591e15a74298f: "allineato agli assi" already uses "assi", the correct plural of the glossary word "asse"; the checker missed the inflection.
- `site/content` 8813feb612becd0e: "la corsa degli assi" already uses "assi", the correct plural of the glossary word "asse"; the checker missed the inflection.
- `site/content` c9c7b7f5f7c4c037: "coni" is the correct plural of the glossary word "cono" (spindle/holder cone); the checker missed the inflection.
- `site/content` 7cc382ca03c8d5aa: "sui coni BT40, ..." already uses the correct plural of the glossary word "cono" (spindle/holder cone); the checker missed the inflection.
- `site/content` 7fe68f312a9c0328: datum here is a placement frame (X, Y, Z and three turns), not a reference line; 'linea di riferimento' would be wrong, 'riferimento' is right (other sense: datum)
- `site/content` f7635e4d2c9944d3: face here is a surface of the part or fixture used for mating, not the facing operation; 'faccia' is right (other sense: face)
- `site/content` ddd1a197cbbc5645: 'turning work' is the workpiece rotating about X on a 4th axis, not lathe work, and face is the surface the rotary is bolted to, not the facing operation (other sense: turning, face)
- `site/content` 91d701a2e5ab766d: sheet here is flat stock of any material on a router with a spoilboard; 'lamiera' means sheet metal only, so 'lastra' is right (other sense: sheet)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 664 uses, 500 ok, 161 other sense, 3 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 9189 uses, 7726 ok, 1445 other sense, 18 violations.

## Time and tokens (without reads 3 and 4)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 100 | 428 | 3294013 | 3553599 | 1060025 | 24.13 | 97 |
| glossary | 51 | 204 | 277917 | 665475 | 28992 | 2.94 | 7 |
| read1 | 100 | 400 | 2328163 | 2972262 | 164754 | 22.52 | 27 |
| read2 | 100 | 400 | 2243403 | 2950815 | 110490 | 20.75 | 21 |
| retry | 16 | 64 | 119427 | 246841 | 14219 | 0.64 | 2 |

Wall time: 2026-12-23 09:48 PST to 2026-12-23 10:50 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-24)

CamCraft's pages changed between `8384d13d6b` and `97e7fdadf5`. The run translated the 107 segments that were new or changed, with steps 1 to 5
above.
This section was the whole report for a time: the run had written it over the records above. They came back on 2026-12-25 (CamCraftLabs#1315),
and the segments of the run were compared with the decisions in them.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 0 class A in 107 warning segments (0.00 in 100).

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 1 | 1 | 0 | 0 / 0 (0) | 0 / 0 (0) | not run | 0 / 0 |
| site/content | 106 | 106 | 0 | 2 / 7 (9) | 0 / 1 (1) | not run | 2 / 12 |

### Compared with the decisions above (2026-12-25)

The comparison was a search for the words of the decisions and a look at each hit beside the English, by one Claude Opus agent; it was not
a new meaning read. Three of the 107 segments had lost a decision:

- **Clearance height and plane** (`23b285a1`, `0954e768`): *distanza di sicurezza* is a gap. Now *altezza di sicurezza* and *piano di sicurezza*,
  declared as another sense, as above.
- **Exit point** (`f39a3b04`): *punto di estrazione* and *semiretta di estrazione*, now *di uscita*, declared as another sense.

The corrected segments went through the tool's text checks, then `build` and `check`: 0 page errors, 0 segments missing.
The numbers under "Check" are those of the run. The glossary has more Italian words since then, so a check of today names more flags; these
are not worked through here, and `site-check.json` is still the one of the run.

### Glossary flags kept, with the reason

- `site/content` be7e701d74710dfd: Here 'clamp' is a machine clamping function switched by an M code (M10/M11), not a strap clamp set by hand on the work; 'brida' would name the wrong device, 'bloccaggio' is right. (other sense: clamp)
- `site/content` c2c8f0ebf34e30a2: Here 'peck' is one single step of the canned cycle, not the drilling method; 'foratura profonda universale' names a whole cycle, so 'in ogni incremento di foratura' is right. (other sense: peck)
- `site/content` fa5dcdbbfd4c8096: "Contour" occurs only in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` c1756c39ece1e257: "Rotary" and "Contour" occur only in the operation names Rotary Parallel and Rotary Contour, inside messages the program prints; both stay in English. (other sense: rotary, contour)
- `site/content` 60ad8d0c4eb91139: "Rotary" occurs only in the operation name Rotary Flow, inside a message the program prints; it stays in English. (other sense: rotary)
- `site/content` 976b1d14ad728596: "Rotary" occurs only in the operation name Rotary Flow, used as link text; it stays in English. (other sense: rotary)
- `site/content` aabcdda6ae53210c: Every flagged term occurs only inside straight-quoted messages that the program prints, which must stay in English; the only prose, 'Common refusals', is translated. 'section' is also the app's Geometry section, not a section cut. (other sense: section, ball-nose, end mill, tool, corner radius, stock to leave, part, axial, stepdown, setup, plunge)
- `site/content` 66a414d2fa797547: 'tool' occurs only inside the straight-quoted message that the program prints, which must stay in English; the prose around it has no 'tool' to translate. (other sense: tool)
- `site/content` 2a42cfaaaad54f5a: The plate here is a fixture or base plate that carries the part, not plate stock; 'lamiera grossa' would be wrong and 'piastra' is right. (other sense: plate)
- `site/content` 2aa76d08b931e040: 'to clamp' is a verb here (grip the stock), not the clamp device; 'serrare' is right and 'brida' would name a device the English does not mention. (other sense: clamp)
- `site/content` d4b6e1d80a527b4c: 'Fit' is the app function that places the fixture against the stock, not a mechanical fit between mating parts; 'accoppiamento' would be wrong. (other sense: fit)
- `site/content` fcaaf87feca23ed7: 'fit' is a verb here (run the app's fit function again), not a mechanical fit between mating parts; 'accoppiamento' would be wrong. (other sense: fit)

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 666 uses, 505 ok, 161 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 9419 uses, 7953 ok, 1463 other sense, 3 violations.

### Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 6 | 24 | 183067 | 169631 | 46343 | 1.21 | 4 |
| glossary | 4 | 16 | 34509 | 63314 | 3803 | 0.36 | 1 |
| read1 | 6 | 28 | 132311 | 213145 | 11914 | 1.34 | 2 |
| read2 | 6 | 24 | 117189 | 160305 | 5797 | 1.09 | 1 |

Wall time: 2026-12-24 12:56 PST to 2026-12-24 12:59 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Third run (2026-12-28)

CamCraft's pages changed between `97e7fdadf5` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 106 segments that were
new or changed (105 of `site/content`, 1 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 16 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 106 segments | 0 / 1 / 0 / 1 |
| 3, 16 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 2 / 0 / 0 |

Class B:

- `42780d53`: "Anche una fresa" said that cutters too store it, not that a cutter also stores it; bare "senso" did not say cutting direction.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 825 uses, 619 ok, 161 other sense, 45 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 11809 uses, 9431 ok, 1498 other sense, 880 violations.
- Violations in the segments of this run: 0.

Open for a native reader: *Fianco di dente* (glossary) for the flank of a V-bit; *fianco* would read better. "Viewport" is written in three ways.

This is not a native review. Tokens and time were not recorded.

## Fourth run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/it.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/it.md`, and the user-guide pages were rebuilt from `485ba2026f`.

No correction came out of the meaning read; pages were rebuilt at `485ba2026f` and checked.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 831 uses, 623 ok, 164 declared another sense, 44 violations.

This is not a native review. Tokens and time were not recorded.
