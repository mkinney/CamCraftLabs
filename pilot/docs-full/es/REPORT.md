<!-- provenance: report of the full docs translation run (xlate-es-job); made by the driver, our own text. -->
# CamCraft docs in Spanish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/es`, started from the pilot memory `pilot/docs-i18n/memory/es`.
- Pages: `pilot/docs-full/es/user-guide` and `pilot/docs-full/es/site` (`build --target labs`).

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
| docs/user-guide | 530 | 530 | 0 | 2 / 13 (15) | 0 / 1 (1) | 0 / 0 (0) | 3 / 8 |
| site/content | 4726 | 4726 | 0 (29 after the first round) | 82 / 146 (227) | 6 / 31 (37) | 1 / 9 (10) | 9 / 179 |

No segment is open: `status` and `check` find a translation for each segment of both parts.

## Read 3

A script listed every segment whose English holds a warning, a prohibition, "only", "not", "never", "must", an order of steps, an axis, a direction, a side, a sign, a limit, a clamp, a spindle or a collision: 3396 of the 5227 different segments (293 of the user guide, 3103 of the site). They were read in 42 parts of about 80, each by a fresh Claude Opus reader with the translator rules and a list of 17 errors that came back in earlier languages.

- **How the read was controlled.** A first try with five parts took seconds for each part and found almost nothing, so it was not counted. In the counted read each reader wrote down, for each segment, the English words that carry the instruction and the Spanish words that carry the same; all segments are in these logs. Each part also had 4 planted errors (a limit, a side, an order or a "not" turned round), which are only in the readers' copies. The readers found 155 of 168. Of the 13 that they missed, 12 drop the word *solo*, most of them in "un solo ..." (one single ...); one is *sin ningún* turned into *con ningún*. The true text of the 168 planted segments was read in 2 more parts.
- **Result.** 1 segment of class A and 9 of class B, all on the site, corrected after a check of each one beside the English. One more finding was not applied ("Puertas de prueba" for test gates is used on the whole page). Because class A is not above 10, there was no read 4.
- **Class A.** Migrating page, `35c6b8461c72abb3`: "Convert inch tool sheets before writing the file" could be read as "convert the sheets to inches". The file must be in millimetres.
- **Class B.** `128f193b9fe863ae` (the material left, not the blank), `83edd9c3bd9a5cc4` (notarized, not certified before a notary), `f7917fff48a3dc54` (edge break, not breakage), `f70452e0366b6437` (Adaptive and Offset rings are two strategies), `f91df1fc462601c6` (two separate values on the operation, not independent of it), `5fd1154a7d56a22e` (the rotary is held, not locked), `bb439b70ef37704f` (verify, not simulation), `12e276d81e244b5d` and `6374162b8a74d5a3` (work offset).
- **The same errors in other segments, corrected too and not counted above.** Work offset was *corrector de trabajo* in 35 segments (the last two above are among them) and *decalaje de origen* in the others; a *corrector* is a tool offset, so all have *decalaje de origen* now, and "work offset origin" is *origen de pieza*. The edge break was *rotura* in 2 more segments of the 3D page.
- **Page errors.** The two headings of the Agie page that did not agree with the references to them (`6e541e7705d8f899`, `2c427be828a44350`) have the words of the references.

This is still a machine read. It does not replace the native review.

## Glossary flags kept, with the reason

- `docs/user-guide` a45a6149cc010c47: "Nominal contour" is the part geometry written to the job, not the contouring operation; "contorno nominal" is correct and "contorneado" would be wrong. (other sense: contour)
- `docs/user-guide` 3573202677212b23: "Reentrant contours" are shapes of the punch outline, not the contouring operation; "contornos entrantes" is correct. The operation name Wire Contour is a token. (other sense: contour)
- `docs/user-guide` dd3c71d2e0f3bb8c: "Closed contour" is a closed profile, as opposed to an open cutoff, not the contouring operation; "contorno cerrado" is correct. (other sense: contour)
- `docs/user-guide` 0a6aaadf6b265acc: "Die cycle" is the wire EDM sequence that cuts the die opening, not a canned or drilling cycle, so "ciclo fijo" and "ciclo de taladrado" would be wrong. "Wire Contour" is the operation name in the app and stays in English. (other sense: cycle, contour)
- `docs/user-guide` 5afdb394c1d8057f: "bore" here is a round hole in the part model that the contour mills in bands, not a hole made with a single-point boring tool; "mandrinado" would name the boring operation, so "agujero" is correct. (other sense: bore)
- `docs/user-guide` b6b24fd44f7a4da5: "index check" is CamCraft's software check of the indexed A/B positions; "cabezal divisor" is a dividing head, a device that is not meant here. "posiciones indexadas" is correct. (other sense: index)
- `docs/user-guide` 8a137c394591fa81: "back to zero" is the angle value 0 of the A and B axes, not the reference point the program measures from; "punto cero" would wrongly suggest a work datum. (other sense: zero)
- `docs/user-guide` 8855d943241e38d5: "bore" is here the round hole that the probe measures, as opposed to a boss, however it was made; "mandrinado" names the boring operation and would limit it to bored holes. "agujero" is correct. (other sense: bore)
- `site/content` 4249ea7790e7ab26: "order" is a stage type inside one 2D path planner (the order of the cuts within a single toolpath), not the order of operations of a job; "secuencia/orden de operaciones" would name the wrong thing, and "orden" is correct. (other sense: order)
- `site/content` ff5ad28997b968e2: The English lists travel separately ("los recorridos"), so "limits" means the machine and setup limits in general; "límites del recorrido" would repeat travel and narrow the sense. "los límites" is correct. (other sense: limits)
- `site/content` e4c4891e150cf735: "rotary" is an adjective here for a type of operation (machining with a rotary axis), not the table device; "mesa giratoria" would narrow it to one piece of equipment, and "con eje rotativo" is correct. (other sense: rotary)
- `site/content` a94770c81dca6459: mesh: 'malla' is the standard Spanish word for a closed triangle mesh (STL); the glossary word 'retícula' means a grid or reticle and is wrong here. (other sense: mesh)
- `site/content` db06a443fae43de9: contour: here it is the imported ISO wire EDM profile, not a side-milling operation, so 'contorno' is right and 'contorneado' is not; datum: 'work datum' is the work coordinate zero ('origen de pieza'), not a reference feature or surface for dimensions. (other sense: contour, datum)
- `site/content` a43bcce1468e054a: taper: here it is the spindle cone of a holder, 'cono'; 'cono Morse' would limit it to one taper standard and 'conicidad' is the taper ratio; bore: here it is the clamping bore diameter of the holder, not a boring operation or a bored hole ('mandrinado'). (other sense: taper, bore)
- `site/content` 783658a64e4f9b79: thread: a software worker thread, 'hilo'; 'rosca' is a screw thread and would be wrong. (other sense: thread)
- `site/content` 3543efbafa2aff75: thread: the software session thread, 'hilo'; 'rosca' is a screw thread and would be wrong. (other sense: thread)
- `site/content` 1fc876dddbe85cb4: 'Turning rotary' is a rotary axis that spins the work for turning, listed among the axes, not a rotary table; 'limits' covers every machine limit (feed, spindle rpm, power, travel), so 'límite del recorrido' would narrow it. (other sense: rotary, limits)
- `site/content` 1ff0e4f58afa9f01: The segment is only a list of post names, which stay in English; 'Wire EDM' is part of each name. (other sense: wire EDM)
- `site/content` ca308e0f3f1de122: 'Rotary axis' is any rotary axis declared in the machine file, in a table or a head; 'mesa giratoria' names only a table, so 'eje giratorio' is correct. (other sense: rotary)
- `site/content` 0a44881de2e01792: 'Rotary axis' is any rotary axis declared in the machine file, in a table or a head; 'mesa giratoria' names only a table, so 'eje giratorio' is correct. (other sense: rotary)
- `site/content` 6b347c80fb948c44: 'Rotary letters and angles' are the axis letters (A, B, C) and angles of rotary axes, including head axes; 'mesa giratoria' would limit the check to tables. (other sense: rotary)
- `site/content` 79efa7162a8a2d76: 'Rotary axis' is contrasted with 'linear axis' and means the axis itself, in a table or a head; 'mesa giratoria' is a device, so 'eje giratorio' is correct. (other sense: rotary)
- `site/content` bba726ef51784455: The rotaries here belong to a trunnion or a tilting head; a head axis is not a table, so 'mesa giratoria' would be wrong and 'eje giratorio' covers both. (other sense: rotary)
- `site/content` 15c4a1fabf3497d7: 'Setups' is the name of an app page and stays in English; 'spoilboard allowance' is the permitted cut depth into the spoilboard, not stock left for a later operation, so 'creces' or 'exceso para mecanizar' would be wrong. (other sense: setup, allowance)
- `site/content` 618cc4f02e62f483: 'through-cut allowance' is the extra depth cut below the sheet (Z -18.3 mm for 18 mm), not stock left for a later operation, so 'creces' or 'exceso para mecanizar' would say the opposite. (other sense: allowance)
- `site/content` 73971d885f41e660: "rotary" here is any rotary axis declared in the machine file, so "eje rotativo" is right; "mesa giratoria" names only a table, would narrow the refusal, and would clash with "mesa de plasma" in the same segment. (other sense: rotary)
- `site/content` 80eaf9910edb5da8: 'rotary axis' is the machine axis (A, B or C), correctly 'eje rotativo'; 'mesa giratoria' is a rotary table, which would narrow the advice to one kind of device. (other sense: rotary)
- `site/content` f8e1f28c32a389bc: Tool compensation here is general (length and radius); "compensación del radio" would wrongly limit it to the radius, so "compensación de herramienta" stands. (other sense: compensation)
- `site/content` 89e1d183bd5d37d1: "Clearance plane" is a Z plane, in Spanish "plano de seguridad"; the glossary words name a distance or a fit gap, not the plane. (other sense: clearance)
- `site/content` 16fc06910268226e: "control" here is part of two function names (tool centre point control, AI contour control), i.e. the act of controlling, not the CNC control unit; "control numérico" would be wrong, and "control del punto central de la herramienta" / "control de contorneado AI" are correct. (other sense: control)
- `site/content` ddbe3116657b9a0b: "datum" here is the workpiece zero (preset) that Heidenhain cycle 247 activates in the control, not a feature or surface that dimensions are measured from; "punto de referencia" is the Heidenhain Spanish term, and "elemento/superficie de referencia" would be wrong. (other sense: datum)
- `site/content` 5c9f400a21574d1d: 'air entry' is an entry for air in the machine file's coolant list, not the tool entering the material; 'entrada de aire' would read as an air inlet. (other sense: entry)
- `site/content` b3d7b7a0fe5f2d96: 'each flute' here counts the cutting teeth (feed per tooth, avance por diente); 'ranura helicoidal' or 'canal' names the groove, which does not cut material, so 'diente' is correct. (other sense: flute)
- `site/content` 8c64f90aac6d0191: 'each flute leaves the cut' means the cutting tooth that takes the chip, not the groove; 'ranura helicoidal' or 'canal' would be wrong, so 'diente' is correct. (other sense: flute)
- `site/content` da2ebc93968269fa: "the other required checks pass" is the verb: the checks succeed ("se superan"); it is not a tool pass, so "pasada" would be wrong. (other sense: pass)
- `site/content` 8a78a5233b103c20: "malla" is the standard Spanish CAD/CAM word for a triangle (STL) mesh; the glossary word "retícula" means a grid or reticle and would be wrong here. (other sense: mesh)
- `site/content` 679fda38b2b13ba8: Facing stands here with squaring and pockets, so it is face milling, "planeado"; the glossary word "refrentado" is mainly the lathe operation and would mislead, as turning is listed separately. (other sense: facing)
- `site/content` 9fa1d49729a27475: "post" is a verb here (run the post-processor on the project), not the noun of the glossary; "postprocéselo" is the verb of the same word family as "postprocesado" and is correct. (other sense: post)
- `site/content` feee8ad707b8fd97: "Post page" is the name of an app page (same label as the Post button), so it stays in English; the segment does not speak of the post-processor itself. (other sense: post)
- `site/content` 45add00bfc8ea455: The English means the triangle mesh of the model, which is 'malla' in Spanish CAD/CAM; the glossary word 'retícula' means a grid or reticle, so it is the wrong technical word here and the glossary row should be corrected to 'malla'. (other sense: mesh)
- `site/content` 0714c0f7f6d08f02: 'Rotary' is an adjective here for a type of operation (machining about a rotation axis), not the rotary table; 'mesa giratoria' would name a device the English does not mention, so 'rotativa' stands. (other sense: rotary)
- `site/content` 0257e6653c8faf10: 'malla' is the standard Spanish CAD/CAM word for a triangle (STL) mesh; 'retícula' means a grid or reticle and has the wrong technical sense here. (other sense: mesh)
- `site/content` 1a362ffef5dfdbbf: This is milling the top of a block, which is 'planeado'; 'refrentado' is chiefly the lathe word for facing the end of a turned part. (other sense: facing)
- `site/content` 7ca2575eaa070f3a: 'stock' here is the material left on the part for the final pass (allowance), not the raw block or billet, so 'pieza en bruto' or 'tocho' would be wrong. (other sense: stock)
- `site/content` 336cbcdfff6b7b99: "limits" here means the limits of the whole machine (axes, spindle or wire, tool changer, rotary table), not only axis travel; "límites del recorrido" would narrow the English, so "sus límites" stands. (other sense: limits)
- `site/content` 55d0e29ae40b5485: 'rotary axes' are the axes in general, in a table or a head; 'mesa giratoria' names only a table, so 'ejes giratorios' is right. (other sense: rotary)
- `site/content` fe72c392f3a966e6: Heading about rotary axes in general, including tilting heads; 'mesa giratoria' would limit it to tables. (other sense: rotary)
- `site/content` 395e907ea04d626e: The two rotaries of 3+2 work are axes that can sit in the table or the head; 'mesa giratoria' would be too narrow. (other sense: rotary)
- `site/content` ef9edc408c9582db: The English says 'rotary axis', not table; 'eje giratorio' is the exact term. (other sense: rotary)
- `site/content` d3f5282af855597f: The machine file states a rotary axis, not a table; 'eje giratorio' is the exact term. (other sense: rotary)
- `site/content` 0a8dd4679ada05b7: Label for rotary axes in general; 'mesa giratoria' names only a table. (other sense: rotary)
- `site/content` e90552631c5a4880: 'index swing' is the turning motion to a fixed angle; 'cabezal divisor' is the indexing head, a device, so 'giro de indexado' is right. (other sense: index)
- `site/content` d1a9635b310bc524: 'rotary moves' are moves of the rotary axes, in a table or a head; 'mesa giratoria' would be too narrow. (other sense: rotary)
- `site/content` 2bbb6e56a2c9645f: A 'tilting rotary' is any axis that tilts the tool relative to the work, also in a head; 'mesa giratoria' would be wrong for a head. (other sense: rotary)
- `site/content` b548ae6077af7f1d: A 'rotary letter' is the address letter of a rotary axis (A, B, C), not of a table. (other sense: rotary)
- `site/content` 7738f2fb9e8c6eaf: The travel range belongs to the rotary axis, in a table or a head; 'mesa giratoria' would be too narrow. (other sense: rotary)
- `site/content` 8247571b84abeb5d: 'a lone rotary about X' is a single axis of rotation about X; the text does not say that it is a table. (other sense: rotary)
- `site/content` f7ec273446bd0e96: The rotaries here are the axes of a tilt head, where one carries the other; 'mesa giratoria' would be technically wrong. (other sense: rotary)
- `site/content` 1ed32c072c809533: 'Index swing' is the turning motion to a fixed angle; 'cabezal divisor' is the indexing head, a device, so 'Giro de indexado' is right. (other sense: index)
- `site/content` fcd20f42aaa343c1: 'indexes' is a verb for the motion of the rotary table; 'cabezal divisor' is a different device, so 'haga un giro de indexado' is right. (other sense: index)
- `site/content` 2c33576908627e14: The rotary here carries the head, not the work, so 'mesa giratoria' (a table) would be wrong; 'eje giratorio' is the correct sense. (other sense: rotary)
- `site/content` dc59ff3b26603fb8: The rotary here is any tilting rotary axis, in the table or in the head; 'mesa giratoria' would limit it to a table, so 'eje giratorio basculante' stands. (other sense: rotary)
- `site/content` 5c19881c75c669ce: Index here is the indexing motion (the swing to a fixed angle), not the device; 'cabezal divisor' is an indexing head, so 'giro de indexado' stands. (other sense: index)
- `site/content` c392a057a79cc6c9: "index" is the indexing move that is posted; "cabezal divisor" is a dividing head, a device, so "indexación" is right. (other sense: index)
- `site/content` da44a7415c2cc291: "rotary" is any rotary axis of the machine, also a tilting one or one in the head; "mesa giratoria" is only a table, so "eje giratorio" is right. (other sense: rotary)
- `site/content` f3eb966562dcc44d: "index swing" is the swing during the indexing move; "cabezal divisor" is a dividing head, a device. (other sense: index)
- `site/content` 3cebcf0cc2fee6b9: This is face milling on a tilted plane; "refrentado" is mainly the turning term, and "planeado" is the milling word. (other sense: facing)
- `site/content` 3d0eaece08e7ebad: "post" is a verb here (do not post); "postprocese" is the verb of the same word family as the glossary noun "postprocesado". (other sense: post)
- `site/content` f00a860c7febeef1: "control" is the tilted-plane setting in the CamCraft app, not the CNC control; "control numérico" would be wrong. (other sense: control)
- `site/content` f6d82d39636ce6a1: The rotary here can turn the tool or the work, so "mesa giratoria" would be wrong; "index" is the indexing move, not a dividing head. (other sense: rotary, index)
- `site/content` dd1ee5390d786c83: "rotary" is each rotary axis, in the table or the head, in contrast to the linear axes; "eje giratorio" is right. (other sense: rotary)
- `site/content` 678d36dce1429485: "rotary" is the C axis of the spindle and then an adjective for the work; a mill-turn spindle is not a "mesa giratoria". (other sense: rotary)
- `site/content` fe79f836fa03ddbc: "rotary angles" are the angles of all rotary axes, in the table or the head; "ejes giratorios" is right. (other sense: rotary)
- `site/content` 5219e3c6cc9315ce: "rotary" is the rotary axis about X in the kinematic chain, not necessarily a table; "eje giratorio" is right. (other sense: rotary)
- `site/content` 413aa0151f1c018f: "rotary dynamics" is the motion of the rotary axes under the control, in the table or the head; "ejes giratorios" is right. (other sense: rotary)
- `site/content` 8e3704920edbd0d0: "rotary" is any rotary axis stated in the machine file, including a tilting or head axis, with a direction; "mesa giratoria" names only a table, so "eje giratorio" is right. (other sense: rotary)
- `site/content` b042c1f455d5312a: "rotary" is a rotary axis with an axis letter and a direction, including a tilting axis; "mesa giratoria" would limit it to a table, so "eje giratorio" is right. (other sense: rotary)
- `site/content` f548c46639dcf723: "Indexes" is a verb here (positions the trunnion at fixed angles); "cabezal divisor" is a dividing head, a different device, so "posiciona de forma indexada" is right. (other sense: index)
- `site/content` 3be43381ac2e08ef: "rotary layout" is the arrangement of the rotary axes (A about X, AC), not a table; "mesa giratoria" would be too narrow, so "ejes giratorios" is right. (other sense: rotary)
- `site/content` 646bb1dd6b5c1727: "path" occurs only inside the quoted program message, which stays in English; the translated prose has no "path" to render.
- `site/content` f89173813920858d: "cut" occurs only inside the quoted program message, which stays in English; the translated prose has no "cut" to render.
- `site/content` 55782e71d240afb1: "Passes" is only the name of an app tab here, and UI labels stay in English; the other "pass" is inside the token (Pass count), so no shop term is left to translate as "pasada". (other sense: pass)
- `site/content` 71e24c46aabb5f14: "Rotary Contour" is the name of an operation in the app and stays in English; no rotary table and no general contouring is meant. (other sense: rotary, contour)
- `site/content` 19a3cd4206b262a6: "Rotary Flow" is the name of an operation in the app and stays in English; no rotary table is meant. (other sense: rotary)
- `site/content` 43be100fc5728b0f: "Rotary Parallel" is the name of an operation in the app and stays in English; no rotary table is meant. (other sense: rotary)
- `site/content` c64557b6f04db055: "Rotary Flow" is the name of an operation in the app and stays in English, also in the link text; no rotary table is meant. (other sense: rotary)
- `site/content` 3bd76f34a127b74b: "Rotary Flow" is the name of an operation in the app and stays in English; no rotary table is meant. (other sense: rotary)
- `site/content` 38d2d90d68e10b83: "Rotary Parallel" and "Rotary Contour" are operation names, here inside messages that the program prints; they stay in English. (other sense: rotary, contour)
- `site/content` d51fb27163c2827a: "3D Finish" and "Rotary Guided" are names of operations in the app and stay in English; no finishing pass in general and no rotary table is meant. (other sense: finish, rotary)
- `site/content` 8d072a80b555d1f0: The heading is the name of the operation "Rotary Offset" and stays in English; "corrector" or "mesa giratoria" would be the wrong sense. (other sense: rotary, offset)
- `site/content` a0ff88bc70fec873: "Rotary Contour" and "Rotary Parallel" are names of operations in the app and stay in English. (other sense: rotary, contour)
- `site/content` ab1f143fae8f2445: "Rotary Offset" is the name of an operation in the app and stays in English; no control offset and no rotary table is meant. (other sense: rotary, offset)
- `site/content` 69f2a6299f5305d3: "Around a bore" describes the round path of a helical entry, not a boring operation or a bored hole; "mandrinado" would name the wrong operation, so "agujero" stands. (other sense: bore)
- `site/content` e1a2c10549f010fa: "Rotary Offset" is the name of an operation in the app and stays in English; no control offset and no rotary table is meant. (other sense: rotary, offset)
- `site/content` 975eab4b45b1c007: "Entrada y salida" covers both lead-in and lead-out; "movimiento de aproximación" would name only the approach, and "paso helicoidal" is the lead of a helix, a wrong sense here. (other sense: lead)
- `site/content` d807fd4767e3158d: "band order" is the spatial order in which the guide chains are picked along the surface, not a sequence of machining operations; "en el orden en que se suceden las bandas" says this correctly, and "orden/secuencia de operaciones" would be wrong. (other sense: order)
- `site/content` 0c359ef074ba9030: Here 'bore' is any existing cylindrical hole in the model picked as a datum, not the boring operation or a hole finished by boring; 'mandrinado' would wrongly limit the pick to bored holes, so 'agujero' is right. (other sense: bore)
- `site/content` 17f193c08d05cdff: Here 'clearance' names a height level (clearance height), for which 'altura de seguridad' is the usual CAM term; 'distancia de seguridad' is an approach distance, and 'juego' and 'holgura' are fit clearances. (other sense: clearance)
- `site/content` c7a9ff00ae0db82c: "sheet" here is a sheet body (an open surface model with a free border), not a drawing page or sheet metal stock; "cuerpo de superficie" is the correct CAD term, and chapa/hoja/lámina would be wrong. (other sense: sheet)
- `site/content` f4e8602091184984: "limits" is a verb here (a boundary restricts the path), not the travel limits of the machine axes; "límite del recorrido" would be wrong. (other sense: limits)
- `site/content` 1545a530931d1f3c: "zero" is the number 0 as a field value, not the reference point; "punto cero" would be wrong. (other sense: zero)
- `site/content` f889a7577997e5cb: "zero" is the number 0 as an allowance value, not the reference point; "punto cero" would be wrong. (other sense: zero)
- `site/content` 5606b84c06a796c6: "Cut Z" is the name of an app field and stays in English. (other sense: cut)
- `site/content` c89d2bc3217f145d: "cut" occurs only in the app field name "Cut Z", which stays in English. (other sense: cut)
- `site/content` ce394afba2626a93: "through" is an adverb of the verb "cut" (keep cutting straight across), not a through feature; "pasante" would be wrong. Separate point for review: "de los agujeros" is not in the English. (other sense: through)
- `site/content` 26925375e2142a88: Here 'bores' are large round holes whose wall an end mill follows in a 2D contour operation; 'mandrinado' names boring with a single-point tool, which would be the wrong process, so 'agujeros de gran diámetro' stands. (other sense: bore)
- `site/content` 9c0b61be518a7a86: "grazing allowance" is the permitted tolerance for a grazing contact in the wall check, not material left for a later operation; "exceso para mecanizar" or "creces" would be wrong, "margen admitido" is right. (other sense: allowance)
- `site/content` ae33d25f4597a74e: Here 'bore' is any hole or inside contour that a milling tool must fit into (Contour, Side Inside), not a hole made by precision boring with a single-point tool; 'mandrinado' would name the wrong operation, 'agujero' is right. (other sense: bore)
- `site/content` a7f2a7cefda3027d: "Order" is the order of the rings (and rows) inside one operation, not the sequence of operations; "orden de operaciones" would be wrong, and "orden de anillos" is exact. (other sense: order)
- `site/content` a8e839f2453d2fba: "Air" is the empty space outside the stock where the cut starts, a place, not feed motion in empty space; "en vacío" would suggest air cutting, and "desde fuera del material" is exact. (other sense: air)
- `site/content` 4141db0db4230a2e: "Cut over" is a verb (the tool machines across the hole), not the noun for one cut; "se mecaniza por encima" says this. (other sense: cut)
- `site/content` 3ca0472ac96f3ab8: "Bore" is the starting opening of the spiral, the size of the tool disc, not a hole made with a single-point boring tool; "mandrinado" would name a wrong operation. (other sense: bore)
- `site/content` b4896328ffb066b6: Order here is the sequence of rings inside one operation; 'orden de operaciones' would wrongly mean the sequence of operations. 'orden de anillos' is correct. (other sense: order)
- `site/content` fdbc9c9a18741ff9: Order here is the sequence of rings inside one 2D Offset operation, not the sequence of operations. 'orden de corte' is correct. (other sense: order)
- `site/content` f1d4cef1b91cab83: Bore here is the existing inner hole of a hollow boss, not a hole made by boring; 'mandrinado' names the single-point boring process and would be wrong. (other sense: bore)
- `site/content` 5f35df0b44c2ab11: Order here is the Auto ring sequence inside one operation, not the sequence of operations. 'orden de anillos' is correct. (other sense: order)
- `site/content` 5e4567248214eff7: The English says 'ring order': the sequence of rings inside one operation, not the sequence of operations. 'orden de los anillos' is correct. (other sense: order)
- `site/content` 3f5f13e1c21c4c0e: Order here is the reversed sequence of the same rings inside one operation, not the sequence of operations. 'orden inverso' is correct. (other sense: order)
- `site/content` 12514f8ba73a089e: "Offset" occurs only as a name here: the Offset ring pattern (next to Waterline) and the operation 2D Offset; both names stay in English, and no control offset or shift value is meant. (other sense: offset)
- `site/content` f8fb0f8177816236: "Entry bore" is the opening a milling tool cuts to start the slot, not a hole enlarged with a single-point boring tool; "mandrinado" would name the wrong operation, "agujero de entrada" is right. (other sense: bore)
- `site/content` 99e2344c58fa34d3: "Bore edges" here means the inner edges of any hole loop in a 2D profile, as opposed to boss edges; no hole is being enlarged with a single-point boring tool, so mandrinado/mandrinar would be the wrong technical sense. (other sense: bore)
- `site/content` f7dcbfba8e3cf529: "2D Chamfer" is the name of the CamCraft operation and stays in English; the segment does not use chamfer as a common noun. (other sense: chamfer)
- `site/content` f3e799849c24c1a3: "Bores" here are cylindrical holes of any origin found by hole detection, not holes enlarged with a single-point tool; "mandrinado" would name a boring operation, so "orificios" is right. (other sense: bore)
- `site/content` 32cd1f7b8ddecf1f: "core" here is the uncut material a helix leaves in the middle of a hole, not a mould half or casting core; "noyo" would be wrong, "núcleo" is right. (other sense: core)
- `site/content` 4ab1b70f1a1dd3ae: "leave stock" here is the allowance left for the finishing pass, not the raw block; "creces" is right, "pieza en bruto" or "tocho" would be wrong. (other sense: stock)
- `site/content` 718381da37e1f5ff: "order" here is the order of the offset rings within one level, not the sequence of operations; "orden de los anillos desfasados" is right, "orden de operaciones" would be wrong. (other sense: order)
- `site/content` 78c2a11365af21af: "area controls" are app settings that limit the machined area, not the CNC control unit; "control numérico" would be wrong, "controles de área" is right. (other sense: control)
- `site/content` 886e368e60fcf9b9: "Lead in / Lead out" is the name of a tab in the app, not the approach or exit move; screen names stay in English. (other sense: lead-in, lead-out)
- `site/content` a93f4cb4c86f3325: "stated machine limits" means all limits declared for the wire machine, not only axis travel; "límite del recorrido" would narrow the meaning, "límites declarados de la máquina" is exact. (other sense: limits)
- `site/content` 6cbf77c803d14188: 'Wire Contour' is an operation name that stays in English, and 'part contour' is the geometric outline of the part (contorno), not the contouring operation (contorneado). (other sense: contour)
- `site/content` 29511e2f5307e70c: 'Order' is the list position of skim passes inside one Wire Contour operation; 'orden de operaciones' would wrongly say that whole operations are reordered. 'Orden de esas pasadas' is exact. (other sense: order)
- `site/content` c054d8ce4837a2a2: 'Cut' occurs only in the wire product name 'Berco Cut', which stays as it is; 'nominal contour' is the programmed geometry (contorno nominal), not the contouring operation (contorneado). (other sense: cut, contour)
- `site/content` 274195dc5a3db251: 'Datum' is the work zero of the job, checked on the control with travel and offsets (origen de pieza), not a reference feature or surface on the part that dimensions are measured from. (other sense: datum)
- `site/content` 2e31c30b8993c825: Here 'cavity' is any recess that a sinker EDM burns into a workpiece, not a mould half; 'cavidad del molde' would add a mould that the English does not mention, and plain 'cavidad' is the correct word. (other sense: cavity)
- `site/content` 816d00e94844b902: Here 'cavity faces' are the faces of any recess to be burned (pockets, L shapes, rotated rectangles), not of a mould half; 'cavidad del molde' would wrongly limit it to moulds, and plain 'cavidad' is correct. (other sense: cavity)
- `site/content` 8c1bcfaf3c25142a: 'cavity' here is any recess that the electrode burns into a workpiece (blind cavity, rib, detail), not a mould half; 'cavidad del molde' would add a mould the English does not mention, and plain 'cavidad' is correct. (other sense: cavity)
- `site/content` 78567176cf274d26: The whole segment is a message that the program prints, in straight quotes, so it stays in English; 'contour' and 'part' are literal words of that message, and Spanish glossary words would not match the screen. (other sense: contour, part)
- `site/content` 5e0c664ecd958491: "would pass through a groove wall" is the verb 'to go through', correctly 'atravesaría'; 'pasada' is the noun for one trip of the tool and would be wrong here. (other sense: pass)
- `site/content` 09e4a5d5f2243cd0: Back stock is the material left on the part's end face at part-off for a later facing pass (an allowance), not the raw bar; pieza en bruto or tocho would name a rear blank. (other sense: stock)
- `site/content` 0ec526c6a8c6e104: 'form gauge' here is the cutting form tool with a ground crown that sinks the groove, not a measuring gauge; 'calibre' or 'galga' would name a measuring tool, so 'herramienta de forma' stands. (other sense: gauge)
- `site/content` 6363a8b3cc487e32: 'leads' here are both the lead-in and the lead-out of the waterjet cut; 'movimiento de aproximación' covers only the approach and 'paso helicoidal' is a thread or helix lead, so 'movimientos de entrada y de salida' stands. (other sense: lead)
- `site/content` df6efd1aa95beb28: 'lead' here is either the lead-in or the lead-out of the waterjet cut; 'movimiento de aproximación' would drop the lead-out and 'paso helicoidal' is a thread or helix lead, so 'movimiento de entrada o de salida' stands. (other sense: lead)
- `site/content` b8dc94dd569be679: These are work offsets (G54-G59), for which 'decalaje de origen' is the standard CNC term; 'corrector' and 'compensación de longitud' mean tool offsets, and 'desfase' suggests a shifted path or a phase shift. (other sense: offset)
- `site/content` 8b597b8365f7ab5e: The number is that of a work offset (default 6 = G54-G59), so 'decalaje de origen' is right; 'corrector' would read as a tool offset number, and 'desfase' suggests a shifted path or a phase shift. (other sense: offset)
- `site/content` 3030189e569228b2: 'Rotary' is an adjective of 'axes' here: 'ejes rotativos' is correct; 'mesa giratoria' is a rotary table, which the English does not name and the machine may not have. (other sense: rotary)
- `site/content` d01bfe573e4c794b: 'Rotary' describes the axes ('ejes rotativos'), not a rotary table; 'zero' is the zero-degree angle of those axes, not the reference point 'punto cero'. (other sense: rotary, zero)
- `site/content` 9c4a3e6d94edfd71: The script writes a rotary axis ('eje rotativo'), not a rotary table; 'mesa giratoria' would name a different thing. (other sense: rotary)
- `site/content` d838af5baea7c3ef: offset here is the work offset (G54 type zero shift), in Spanish 'decalaje de origen'; 'corrector' and 'compensación de longitud' mean tool offsets and 'desfase' is a curve or path offset, so each would be wrong. (other sense: offset)
- `site/content` d19402fb9ee4d5e9: rotary words are the program words of the rotary axes (A, B, C) given in millidegrees, not a rotary table; 'mesa giratoria' would be wrong, 'ejes rotativos' is right. (other sense: rotary)
- `site/content` fe0b3321e596a639: offset n (0–5) is the indexed work offset that the probe sets, in Spanish 'decalaje de origen'; 'corrector' and 'compensación de longitud' mean tool offsets and 'desfase' is a curve or path offset. (other sense: offset)
- `site/content` fa8f220929606851: rotary words are the program words of the rotary axes in the record, not a rotary table; 'mesa giratoria' would be wrong, 'ejes rotativos' is right. (other sense: rotary)
- `site/content` 12e61efc7a9cc2d8: offset index is the index of the work offset (legacy G-word such as G54), in Spanish 'decalaje de origen'; 'corrector' and 'compensación de longitud' mean tool offsets and 'desfase' is a curve or path offset. (other sense: offset)
- `site/content` ffe5fff9a66068de: Here 'contour' is the geometric cut loop of the torch (outer/inner/open) that has an id, not the milling operation; 'contorneado' would name the operation, 'contorno' is right. (other sense: contour)
- `site/content` fb99e07c77c4ff6b: 'Rotary' is an adjective for the feed limit of any rotary axis in degrees/min; 'mesa giratoria' would wrongly limit it to a rotary table, 'eje giratorio' is right. (other sense: rotary)
- `site/content` 82007f5241136f55: 'Explanation table' is a data table in the post, not the machine table; 'tabla' is right and 'mesa' would be wrong. (other sense: table)
- `site/content` 02c5fdf7a8c59e26: The offset is the work offset number (1 to 1000); 'corrector' and 'compensación de longitud' mean tool offsets and 'desfase' a path shift, so 'decalaje de origen de pieza' is right. (other sense: offset)
- `site/content` 9992cab93521892a: The offset is a work offset supported by the control and post; the glossary words mean tool offsets or a path shift, so 'decalaje de origen de pieza' is right. (other sense: offset)
- `site/content` 45685fd3a944adb9: 'Rotary' describes rotary-axis behavior in general; 'mesa giratoria' would wrongly limit it to a rotary table, 'ejes giratorios' is right. (other sense: rotary)
- `site/content` 699dddc5c896913b: 'Contour' is the torch cut contour (geometry data) that the warning concerns, not the milling operation; 'contorno' is right and 'contorneado' would be wrong. (other sense: contour)
- `site/content` c494ddb96f51b0ae: This is the milling operation Face (Cut Z, levels, protected items): face milling is 'planeado'; 'refrentado' is mainly the lathe word for facing an end. (other sense: facing)
- `site/content` 4bbc9bf2a18f2876: 'bore' is the receiving hole of the VDI sleeve that holds the bar, not a boring operation or a bored hole in the work; 'mandrinado' would name the machining. (other sense: bore)
- `site/content` 7525b96d69997f78: 'bore' is the round or Weldon receiving hole of a sleeve or adapter, not a boring operation; 'mandrinado' would be the wrong sense. (other sense: bore)
- `site/content` b1935101b6e97401: 'bore' is the receiving hole in which the bar sits, and 'bore stop' its depth stop; 'mandrinado' would name a boring operation. (other sense: bore)
- `site/content` 621fb3269d9d284a: 'bore' is the round or Weldon receiving hole that holds the shank, not a boring operation; 'mandrinado' would be the wrong sense. (other sense: bore)
- `site/content` 5654548c4b9b62f3: 'bore stop' is the depth stop in the receiving hole of the sleeve or adapter; 'mandrinado' would name a boring operation. (other sense: bore)
- `site/content` d440b64c08abcd5c: 'bore' is the receiving hole of the round-shank adapter that holds the bar, not a boring operation; 'mandrinado' would be the wrong sense. (other sense: bore)
- `site/content` 98a87bc4de1d7350: 'bore frame' is the coordinate frame of the adapter's receiving hole, not of a boring operation; 'mandrinado' would be the wrong sense. (other sense: bore)
- `site/content` 9eada0432b625455: 'bore' is the receiving hole that the bar is in, not a boring operation; 'mandrinado' would be the wrong sense. (other sense: bore)
- `site/content` 8826ff9ee814e6d1: 'bore' is the receiving hole in which the bar is turned to position, not a boring operation; 'mandrinado' would be the wrong sense. (other sense: bore)
- `site/content` 525ce54467bac572: 'bore' is the receiving hole that holds the bar, not a boring operation on the part; 'mandrinado' would mislead here. (other sense: bore)
- `site/content` 60a3c2fa1cd335c8: 'bore' is the receiving hole in which the bar is turned to position, not a boring operation; 'mandrinado' would be the wrong sense. (other sense: bore)
- `site/content` 4761a791a45ae56a: 'rotary' here is the class of rotary-axis machining in a list of operation types, not a table; 'mesa giratoria' would leave out A-axis work, and 'mecanizado con eje rotativo' is correct. (other sense: rotary)
- `site/content` 911364b45dc1a643: 'Rotary axes' are the machine axes (A, B, C), not a rotary table; 'ejes rotativos' is the correct term. (other sense: rotary)
- `site/content` e46baf2ce6b85c7e: 'rotary travels' are the travel ranges of the rotary axes, not of a table; 'mesa giratoria' would narrow the statement. (other sense: rotary)
- `site/content` f6ec5c8b6d1d9737: 'rotary axis' is a kinematic axis with a direction vector, not a table; 'eje rotativo' is the correct term. (other sense: rotary)
- `site/content` 4a988766ca1a88d1: 'Index swing' is the title of a check on the swing motion when the rotary indexes; 'cabezal divisor' names a dividing head (a device), not this motion, so 'Giro de indexado' is correct. (other sense: index)
- `site/content` dba000fe3837f457: "offset" here is the work offset (G54 to G59), in Spanish "decalaje de origen"; "corrector" and "compensación de longitud" mean tool offsets, and "desfase" is a shift of a curve or path, so each would give the wrong sense. (other sense: offset)
- `site/content` 2430f37edf53a132: 'Flute count' here is the number of cutting edges used to compute feed from chip load, not the groove; 'número de dientes' is the standard Spanish term and matches 'avance por diente' in the same segment. (other sense: flute)
- `site/content` 95107766be672c30: 'Flute count' here is the number of cutting edges, an input for the feed calculation, not the groove; 'número de dientes' is the standard Spanish term and matches 'avance por diente' on the same page. (other sense: flute)
- `site/content` 438ccd7f680ee75b: 'Bores' here are the clamping bores of the chuck that take the tool shank, not a boring operation or a bored hole in the part; 'mandrinado' would be the wrong sense, 'agujeros de sujeción' is right. (other sense: bore)
- `site/content` 44e732d11c331458: The sense is the glossary's (STL triangle surface), but the glossary word is wrong for it: 'retícula' reads as a grid or reticle; the standard Spanish CAD/CAM term is 'malla', as in 'cuerpo de malla'. The glossary row should be checked. (other sense: mesh)
- `site/content` f97c2a975dd5ad2d: 'fit' is a verb here: the holder must suit the size of the incoming tool. The noun 'ajuste' would read as a tolerance fit or an adjustment; 'ser compatible en dimensiones con' says the real meaning. (other sense: fit)
- `site/content` 9a206ce278cd2b13: "archivo de malla" is the standard CAD/CAM Spanish for a triangle mesh file (STL); the glossary word "retícula" means a grid, lattice or reticle and would be the wrong technical sense for a mesh file. (other sense: mesh)
- `site/content` ddd1a197cbbc5645: "indexes" is a verb here: the 4th axis rotates the work to an angle ("realiza un giro de indexado"); the glossary word "cabezal divisor" is the dividing head, a device, and does not fit. (other sense: index)
- `site/content` 91d701a2e5ab766d: "through-cut allowance" is how far the cut goes past the sheet into the spoilboard, not material left for a later operation; "exceso para mecanizar" or "creces" would say the wrong thing. (other sense: allowance)
- `site/content` 8d486443e7f4201d: The glossary word is wrong here: "retícula" means a grid, lattice or reticle; the triangle surface (STL) of a fixture is "malla" in Spanish CAD/CAM, and "malla abierta" is the usual term for an open mesh. (other sense: mesh)
- `site/content` 2d25813de918aa04: The glossary word is wrong here: "retícula" means a grid, lattice or reticle; repairing an STL triangle mesh is "reparar la malla" in Spanish CAD/CAM. (other sense: mesh)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 899 uses, 767 ok, 132 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 12069 uses, 10635 ok, 1432 other sense, 2 violations.

## Time and tokens

Without read 3: its tokens were not recorded.

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 438 | 3370934 | 3707433 | 1114193 | 25.00 | 102 |
| glossary | 66 | 266 | 347078 | 849575 | 44336 | 3.83 | 9 |
| read1 | 102 | 408 | 2287096 | 2921116 | 189468 | 22.67 | 30 |
| read2 | 102 | 408 | 2180590 | 2901657 | 113587 | 20.30 | 21 |
| retry | 7 | 28 | 47650 | 104126 | 5488 | 0.26 | 1 |

Wall time: 2026-12-23 08:36 PST to 2026-12-23 09:48 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `322142d5cf` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 203 segments that were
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
| 2, all 203 segments | 2 / 10 / 7 / 2 |
| 3, 42 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class A:

- `54bd2f2c`: Z stop / upper stop were "tope" (workholding stop); now travel limit. M-code clamp was "brida"; now clamping mechanism.
- `413ecf4c`: "plunges under it" read as plunging below the part; now down to the part in that pose. C stamp was "marca C".

Class B:

- `b6a16b5c`: "a post" was "archivo de postprocesado", readable as the posted file; now the post-processor.
- `a2b06200`: "cannot tell from air" was "corte en vacío" (an air cut); now air.
- `c2c8f0eb`: Added "pasante o no pasante" (through or blind), not in the English; removed, "through" declared.
- `26bdeb1f`: G50 S "alone before" G96 read as "only before" G96; now "en solitario".
- `de48e0f5`: Lead angle was explained as the angle of the lead-in move; now tilt along the feed.
- `23b285a1`: "part turned about Y" read as an already turned part; now a part that rotates about Y (same for X).
- `5b4707d5`: "bridged hole" read as a hole with a physical bridge; now a hole the passes cross without lifting.
- `f39a3b04`: "order" of the rings was "secuencia de operaciones" (operation sequence); now "orden", declared.
- `5fe489ae`: "field engine" was "motor de campo" (a motor); now the height-field simulation engine.
- `2aa76d08`: "held with its distance" did not say that the post is blocked and the message gives the distance.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 905 uses, 771 ok, 132 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 12720 uses, 11125 ok, 1470 other sense, 125 violations.
- Violations in the segments of this run: 0.

Open for a native reader: *retenido* for a held post; *bloqueado* would be clearer. *Pasada en vacío* for a spring pass can read as an air cut.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. Glossary flags kept, with the reason (below).

### Glossary flags kept, with the reason

- `809aaedb`: "square" (needs escuadrar): "Una esquina en ángulo recto" names the corner; the kept wording of the unchanged sentence, and escuadrar is the action of squaring. Kept.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/es.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 809aaedb: declare other_sense "square" (glossary "escuadrar" is the verb to square a block, not a 90-degree corner; matches prior segment).

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 914 uses, 778 ok, 134 declared another sense, 2 violations.

This is not a native review. Tokens and time were not recorded.
