<!-- provenance: report of the full docs translation run (xlate-zh-CN-job); made by the driver, our own text. -->
# CamCraft docs in Simplified Chinese (zh-CN): full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/zh-CN`, started from the pilot memory `pilot/docs-i18n/memory/zh-CN`.
- Pages: `pilot/docs-full/zh-CN/user-guide` and `pilot/docs-full/zh-CN/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stayed open (none is open now).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third meaning read of the segments with a warning, an order, a side or a limit: see "Read 3".

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|
| docs/user-guide | 81 | 81 | 0 | 0 / 0 (0) | 0 / 2 (2) | 2 / 1 |
| site/content | 4707 | 4707 | 0 | 25 / 74 (98) | 4 / 21 (24) | 53 / 120 |

The first version of this table said that 10 segments of `site/content` were still refused. On the commit of that version
`status` already gave 0 segments to translate and `build` left 0 in English: they had been answered later in the run.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning word, a prohibition or a condition (`only`,
  `not`, `never`, `must`, `no`, `unless`, `except`, `until`, `refuse` and so on), an order word (`before`, `after`, `first`,
  `then`, `last`, `next`), an axis, a sign, a direction or a side (`climb`, `conventional`, `clockwise`, `left`, `right`,
  `inside`, `outside`, `above`, `below`, `radial`, `axial` and so on), a limit, a clamp, a spindle, a rapid, a collision or
  a gouge. That is 3302 of the 5227 segments, in 41 parts of about 80, one reader for each part.
- **Test of the reader:** 28 faults were put into a copy of 4 parts by a script (left/right, before/after, a lost "only" and
  so on). The same reader found 24 and reported nothing else. Of the 4 that it missed, 2 did not change the meaning and 1
  weakened an "only if". The last was a real miss: left for right in one long segment. So a script then compared the side
  and direction words of the two languages in all segments, and each difference was looked at: no fault.

| Read 3 | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 3 | 6 | 8 |
| Same fault in another segment, found by a search after the read | 0 | 1 | 1 |

Each correction was compared with the English before it was applied; two got other words than the reader proposed. All went
through `plan` and `apply`. A fresh reader then read the changed segments again and found nothing. Class A is not above 10,
so there was no fourth read.

- **A, `456c9322df9052c4` (Agie):** CamCraft enters the nearest wall *of those that have* the lead and the straight length.
  The page said that it enters the nearest wall, and that this wall has them.
- **A, `0a21e171af4ab2fa` (Helical Bore refusal):** the core stays *because* the hole is too wide. 否则 (otherwise) said the
  opposite.
- **A, `12514f8ba73a089e` (ring links):** the maximum stay-down distance read as a maximum plunge distance.
- **B:** "step budget" (STEP facets) as a number of steps, in two segments; "Offline only" with a second "only"; a `G43.4`
  output path as a toolpath; stock (standard) jaw presets as raw stock; **Undo Turn**, which the app's catalogue shows as
  撤销旋转 (undo a rotation), now has its meaning after it in parentheses. That catalogue row is CamCraft's to correct.
- **Not applied, `128f193b9fe863ae`:** the reader wanted another word than 毛坯 for the stock that a program leaves. The guide
  uses 毛坯 for this in its other segments too (for example `a307acfc8474bbed`), so the meaning is not changed.
- **Not a finding of the read:** `e2525274ecc70619` (the refusals of Rotary Guided) had its 12 whole messages in English
  only. Each now has the Chinese after it in parentheses. This closes 17 of the glossary flags.

Not read a third time: the 1925 segments that the script did not list. This is not a native review.

## Glossary flags kept, with the reason

- `docs/user-guide` 2ecd4e6451e0a9cb: "passes over" is a verb here (the path crosses the centre line), correctly translated as 越过; 走刀 would mean a cutting pass. (other sense: pass)
- `site/content` 1733b26a2dabb47c: Here "finish" is a machining topic listed next to rigidity and chips, meaning the surface finish of the part (表面光洁度), not the finishing pass (精加工). (other sense: finish)
- `site/content` f179920751f54150: joint: here it is the URDF <joint> element of any type (linear or rotary axis), whose standard Chinese term is 关节; the glossary words mean a weld joint (焊接接头, 接头) or one specific joint type (转动副, 移动副, 固定副 ...), so each would be wrong or too narrow. (other sense: joint)
- `site/content` e14cf2cafa4d499e: "Both tools" are MCP software tools, not cutting tools; 工具 is right and 刀具 would be wrong. (other sense: tool)
- `site/content` dc0e2395e017ec8a: "An exit in the air" is the open end of a hole in empty space, not a tool retract move or an air cut; 出口悬空 is right. (other sense: exit, air)
- `site/content` 6e3c905c9651ebfc: "through" means by means of MCP, "path" is a file path, "entry" is a directory entry, and "pass" is a verb (supply a parameter). (other sense: through, path, entry, pass)
- `site/content` a94770c81dca6459: "section" is a section of the G-code program that is counted, not a cut through a part; 程序分段 is right. (other sense: section)
- `site/content` add18ecccda29afc: "the tool returns that refusal" is the MCP software tool, not a cutting tool; 本工具 is right. (other sense: tool)
- `site/content` a43bcce1468e054a: "nose" is the front end of the tool holder, not the tip of an insert or cutter; 刀柄前端 is right and 刀尖 would be wrong. (other sense: nose)
- `site/content` 15c4a1fabf3497d7: "These controls" are app input controls, correctly 控件; 数控系统/控制器 would wrongly mean the CNC control unit. (other sense: control)
- `site/content` 25bd01a5bd9d1b2a: Capitalised "Drill" is the name of the CamCraft operation (an axial Drill), so it stays in English as an app label; it is not the general word for the tool or for drilling. (other sense: drill)
- `site/content` 205845ad39e6503e: Capitalised "Drill" is the name of the CamCraft operation that is refused off-axis, so it stays in English as an app label; it is not the general word for the tool or for drilling. (other sense: drill)
- `site/content` d650ac96b0e2e4fa: "wire post" means the post processor for wire EDM (线切割后处理器), not the electrode wire itself; 电极丝后处理器 would be wrong. (other sense: wire)
- `site/content` 7853c0288b44e7e9: "rest material" is the stock left by earlier operations (残料, the usual CAM term), not the workpiece material type such as steel or aluminium. (other sense: material)
- `site/content` a12157fe9c6e96cb: "surface" here is the physical face of the stock left after the pocket is cut, not zero-thickness CAD geometry; 曲面 would wrongly suggest a surface model or a curved face, so 表面 is correct. (other sense: surface)
- `site/content` ba7520cc2cba5c80: "Parallel" occurs only in the operation name "Rotary Parallel", which stays in English as an app label. (other sense: parallel)
- `site/content` df1d5ee2a317cfb9: "cut" occurs only in "air cut", a test run that removes no material; the set shop term is 空切, also used in the Grbl segment of this page. (other sense: cut)
- `site/content` 58ee9b459bc4c8b8: "Parallel" occurs only in the operation name "Rotary Parallel", which stays in English as an app label. (other sense: parallel)
- `site/content` 16fc06910268226e: "control" occurs only in the function names "tool centre point control" (刀具中心点控制) and "AI contour control" (AI 轮廓控制); it means the act of controlling, not the CNC unit, so 数控系统/控制器 would be wrong. (other sense: control)
- `site/content` c636612db34583f9: 排屑 is the standard shop term for chip evacuation, a contracted compound of 切屑 (排 + 屑) that the checker missed; it matches the page title.
- `site/content` a3adc81effec0015: 排屑 is the standard shop term for chip evacuation, a contracted compound of 切屑 (排 + 屑) that the checker missed.
- `site/content` dcba215915e4322c: 断屑 is the standard shop term for chip breaking, a contracted compound of 切屑 (断 + 屑) that the checker missed.
- `site/content` 5c9f400a21574d1d: Coolant here means the cooling mode, which includes air without a fluid; 冷却液 and 切削液 mean a liquid and would be wrong for air. 冷却模式, 冷却方式 and 刀具内冷 are the correct terms. (other sense: coolant)
- `site/content` 9ec36dd8534ca5b5: "Cut air" is a verb idiom for a run that removes no material; 空切 is the standard shop term for it, while the glossary means a cutting action or the material removed. (other sense: cut)
- `site/content` dc3e622965f0ecea: "Tool changer" is already correct as 换刀装置, the standard compound with 刀 (short for 刀具) that the checker missed; the sense is the glossary sense.
- `site/content` 93b155ec8a7fc892: "Cut into the part" is a verb for the program wrongly entering the finished part (overcut), not a cutting action or removed material as a noun; 切入零件 says this. (other sense: cut)
- `site/content` da2ebc93968269fa: "the other required checks pass" is the verb 'to succeed' (通过), not a tool pass; 走刀 would be wrong here. (other sense: pass)
- `site/content` 81629ab0695bd89a: 顺铣 and 逆铣 are the standard compounds of 铣(削) for climb and conventional milling; the checker missed the short form, and 顺铣削/逆铣削 would be unidiomatic.
- `site/content` 8fc8cda8f4d4cca3: Every 'milling' here is part of climb/conventional milling, already translated with the standard compounds 顺铣 and 逆铣 of 铣(削); the checker missed the short form.
- `site/content` 55c37f14f3f08104: "cut that line" is a verb meaning the slot must pass through the marked line; 切过 says this, while 切削/切除 would mean machining or removing the line. (other sense: cut)
- `site/content` 0c4225d8e881e555: "air cut" is a dry run in air that removes no material; 空切 is the standard shop term, and 切削/切除 would suggest real material removal. (other sense: cut)
- `site/content` cebc4914d03fcafc: cut: only in "air cut", a motion above the workpiece that removes no material; 空切 is the set shop term, 切削/切除 would suggest real cutting. (other sense: cut)
- `site/content` b7e723ba237c0b53: "milling" is only part of the machine name "milling machine", whose standard Chinese term is 铣床 (paired here with 车床 for lathe); 铣削 names the cutting process, not the machine. (other sense: milling)
- `site/content` b75a18537e476707: "passed"/"passes" is the verdict of a check (通过), not a trip of the tool, so 走刀 would be wrong here. (other sense: pass)
- `site/content` b677f7c8c4af3c5d: 定心钻 is the exact word for a spot drill; the glossary word 中心钻 is a centre drill (pilot tip, 60° countersink), a different tool, as the glossary note itself says. (other sense: spot drill)
- `site/content` 938f6407e8fc1368: "through the work offset" is a preposition: the rotary line passes through the work offset point; no through hole or cut through the part is meant, so 通孔/切穿/贯穿 would be wrong and 通过 is right. (other sense: through)
- `site/content` ff68b5db876cee02: "before this check passes" means the check succeeds (通过), not a trip of the tool; 走刀 would be wrong here. (other sense: pass)
- `site/content` b4a062bbf398fc17: 'entry point' is the place where the hole starts on the surface (入口点), not how the tool enters the material; 进刀 would wrongly mean a lead-in move. (other sense: entry)
- `site/content` dcfa88055519bf91: 'part' here is a component of the machine in the machine file's tree (部件), not a workpiece; 零件 would wrongly mean the finished piece. (other sense: part)
- `site/content` 19a3cd4206b262a6: "Passes" is the name of an app tab and stays in English; no tool pass is described. (other sense: pass)
- `site/content` 72b1b54af757e4b5: "Max passes" is the name of an app field and stays in English; the segment has no other "pass". (other sense: pass)
- `site/content` e1a2c10549f010fa: "flutes" here is the fluted section of the tool body checked for clearance, not the number of cutting edges; 刃部 is right and 刃数 would be wrong. (other sense: flutes)
- `site/content` ea47b32b2c870cf6: "cuts its seam" means the wrap calculation splits the surface open along a line; no material is removed, so 切削/切除 would be wrong. (other sense: cut)
- `site/content` 72d5fb61f51c4646: "through the work offset" says that the axis line passes through the work offset position (经过), not that a hole or cut goes all the way through the part; 通孔/切穿/贯穿 would be wrong here. (other sense: through)
- `site/content` f18626c6f9acf9bf: "miter-cut" and "cut at an angle" are participles that describe the shape of the cylinder end (斜切), not a cutting action or the material removed by it; 斜切 is the normal word for a mitered end, and 切削/切除 would wrongly suggest a machining pass. (other sense: cut)
- `site/content` 0f859b1308eb6589: "only part of each turn" means a portion of each revolution, not a workpiece; 零件 would be wrong, and 只有部分 gives the sense. (other sense: part)
- `site/content` 7b46686230faf148: "pass" occurs only inside "Max passes", the name of an app field, which stays in English so the reader can find it on screen. (other sense: pass)
- `site/content` e75477ffb53b3055: "Parallel" occurs only in the operation name Rotary Parallel, which stays in English. (other sense: parallel)
- `site/content` 168fff8671a3b8b1: "Rotary" occurs only in the operation names Rotary Flow and Rotary Guided, which stay in English. (other sense: rotary)
- `site/content` 740ed85cd7160d98: "Rotary" occurs only in the operation name Rotary Flow, which stays in English. (other sense: rotary)
- `site/content` cc140053f71804bd: "Parallel" occurs only in the operation name Rotary Parallel, which stays in English. (other sense: parallel)
- `site/content` b8b8d28feed02d6b: "Rotary" occurs only in the operation name Rotary Flow (link text), which stays in English. (other sense: rotary)
- `site/content` 74d55b82c956ccfb: "Rotary" occurs only in the operation name Rotary Guided (link text), which stays in English. (other sense: rotary)
- `site/content` 5fd1154a7d56a22e: "rests on the part" is the verb (the cutter touches the part, 贴靠), not material left by an earlier tool; 残料 would be wrong. (other sense: rest)
- `site/content` 61f35e43254ed8c4: "Passes" occurs only as the name of the app tab (Passes tab), which stays in English; no tool pass is meant. (other sense: pass)
- `site/content` e2525274ecc70619: "section" is the Geometry section of the app page, and "flute" is the groove on the part that the guides follow, not a cutter's cutting edge (刃). The other 17 flags are closed: see "Read 3". (other sense: section, flute)
- `site/content` 9a430e3a638d42c3: "true touch" means a real, actual contact (真实接触), not runout or truing up the work. (other sense: true)
- `site/content` 1545a530931d1f3c: "zero" is the numeric value of the Floor stock field (零值, 零, 非零), not a reference point on the workpiece. (other sense: zero)
- `site/content` f889a7577997e5cb: "zero" is the numeric value of the allowance (零值, 非零余量, 零余量), not a reference point on the workpiece. (other sense: zero)
- `site/content` 71af4ba132b479ac: "chain ID" is the identifier of a chain, not an inside diameter; 内径 would be wrong. (other sense: ID)
- `site/content` 66da2ca559e9c792: "clearance plane" is a plane at a Z level, 安全平面 in Chinese CAM usage; 安全距离/安全间隙 name a distance or gap, not the plane. (other sense: clearance)
- `site/content` 0cabc366e99e122f: "in equal parts" means equal portions of the remaining stock, not a workpiece; 等分 is correct and 零件 would be wrong. (other sense: part)
- `site/content` 67aba2644ed838b6: "Whole-model, part, avoid and picked paths" are the ways the program handles each geometry source, which refuse before any toolpath exists; 刀具路径 would be wrong. (other sense: path)
- `site/content` 34e33eb7c2d21bb5: The tab name is already translated as 进/退刀, the contracted compound of 进刀 and 退刀; the checker missed 进刀 because of the slash.
- `site/content` 7bd7fed5b17f82fb: 'tool' here is only the MCP software tool, correctly 工具; 刀具 means a cutting tool and would be wrong. (other sense: tool)
- `site/content` d1a1782b5d4cd6c5: 'air' here is empty space without material, not a feed motion; 空程/空切 name the motion and would be wrong. (other sense: air)
- `site/content` 4c057bd5e62ba774: "controls" are the app's input fields for the Trochoidal method, not the CNC control unit; 数控系统/控制器 would be the wrong sense, 设置项 is right. (other sense: control)
- `site/content` fd303bbe1cd13426: "These controls" are the app's settings (max engagement, loop width, microlift), not the CNC control unit; 设置项 is right. (other sense: control)
- `site/content` acb04c06249aceb4: "offset pattern" is the layout of the toolpath rings, not copies of a feature in a row or circle; 阵列 would be wrong, 走刀样式 is right. (other sense: pattern)
- `site/content` a218a15ff2eaa3d6: "Zero" is the numeric value 0 entered in the Floor radius field, not a reference point; 零点 would be wrong. (other sense: zero)
- `site/content` f8fb0f8177816236: The "entry bore" is an entry hole that the end mill opens by milling, not a hole made with a single-point boring tool; 镗孔 would name the wrong process and 内孔 a finished part feature, so 进刀孔 is right. (other sense: bore)
- `site/content` 9d3bcef0125c0a5c: "In one pass" means the user fixes all the items in one go, not a trip of the tool; 一次 is right and 走刀 would be wrong. (other sense: pass)
- `site/content` 9ceec604effa4ced: "zero" is the value of the tip offset (偏置为零), not a reference point the program measures from; 零点 would be wrong here. (other sense: zero)
- `site/content` b7afacb6ab3b4ed8: "only part of ... edge loop" means a portion of the loop, not a workpiece; 一部分 is correct and 零件 would be wrong. (other sense: part)
- `site/content` c05a163c5986f76c: "Boundary settings" is the name of the app's settings group, kept in English as in the other segments (**Boundary** 设置); it is not a limit curve here. (other sense: boundary)
- `site/content` f7dcbfba8e3cf529: "2D Chamfer" is the name of the operation, which stays in English; the segment has no other use of chamfer. (other sense: chamfer)
- `site/content` 212a268b62787438: "chip break" is already 断屑, the standard shop compound of 切屑 (屑 = chip); writing 切屑 out in full would be unnatural in this cycle name.
- `site/content` 87fc6b39835235a6: "drill" is only a verb here ("no holes to drill", "a hole that is not drilled"), with the hole as its object; 钻 + 孔 (可钻的孔, 尚未钻出的孔) says this correctly, while the nouns 钻头/钻孔 would be wrong or repeat 孔. (other sense: drill)
- `site/content` 32cd1f7b8ddecf1f: "core" here is the uncut material the helix leaves standing in the middle of the hole, not a mould core; 型芯 would be the wrong technical sense, and 芯部 is correct. (other sense: core)
- `site/content` 48bb1ee53ddf1469: "cut into the raster" means that the boundaries intrude on the raster area, not a cutting action or removed material; 切入 is right and 切削/切除 would be wrong. (other sense: cut)
- `site/content` 503cecd3eb60807a: "Finish" occurs only in the operation name 3D Finish, which stays in English. (other sense: finish)
- `site/content` 615710fcae0dfe08: "pattern" is the toolpath style (Parallel, Waterline), so 样式 is right and 阵列 (copies of a feature) would be wrong; "reaches" is a verb (hits the ceiling, no surface lies within the radius), not tool reach. (other sense: pattern, reach)
- `site/content` 1ed89d8aa3007a0b: "tool-tip" is already translated by 刀尖, the standard compound for the tip of the 刀具; the checker missed the short form.
- `site/content` 6ee07675cce83566: 'Wire' is only part of the operation name Wire Contour (the wire EDM process), for which the standard term is 线切割; 电极丝 is the electrode wire itself, which is not mentioned here. (other sense: wire)
- `site/content` 91d1d52a52c3e7e6: 'Wire' occurs only in 'wire EDM' and 'Wire Contour', the process, machine and operation names, for which the standard term is 线切割; 电极丝 is the electrode wire itself, which is not mentioned here. (other sense: wire)
- `site/content` e9b35d16b35a82b6: 'Wire' occurs in 'a wire cut', the cutting process, for which the standard term is 线切割; 电极丝 is the electrode wire itself, which appears only inside the code token wire_diameter. (other sense: wire)
- `site/content` f84a38ce5e6514a0: "cut" is a verb for wire EDM here; 切割 is the standard wire EDM word, while 切削/切除 mean chip cutting or material removal. (other sense: cut)
- `site/content` 041c3e25b9b64c71: "cuts to size" is a verb for the EDM wire here; 切到尺寸 says it correctly, while 切削 means chip cutting with a tool. (other sense: cut)
- `site/content` 555a0e37811d025c: "reach" is a verb here: the kerf is too wide to get into the corner, slot or neck; 无法到达 says this, while 可达范围 (tool or axis range) would suggest a distance limit. (other sense: reach)
- `site/content` c054d8ce4837a2a2: "Cut" is only part of the wire product name Berco Cut, which stays as it is. (other sense: cut)
- `site/content` 6c207f7d250b14b8: Wire Contour is the name of an operation; 线切割 is the standard word for wire EDM cutting, while 电极丝 is only the electrode wire itself and would read as the contour of the wire. (other sense: wire)
- `site/content` 86e5a84d094fa366: Wire appears only in the operation name Wire Contour inside a printed message; its gloss 线切割轮廓 names the wire EDM process, not the electrode wire (电极丝). (other sense: wire)
- `site/content` 0da0b63baa0f2457: Wire appears only in the printed prefix "wire contour:", the operation name; its gloss 线切割轮廓 names the wire EDM process, not the electrode wire (电极丝). (other sense: wire)
- `site/content` 8cd19f1cd4c7e7aa: "Blank" here is an adjective for input fields left empty (blank heights, leave it blank), not a piece of stock; 留空 is right and 坯料/毛坯 would be wrong. (other sense: blank)
- `site/content` a9e1b8ebe996fa19: "Reach" here is a verb: the kerf touches the part or cannot get to an edge; 到达 says this, while the noun 可达范围 names a tool's usable length or range. (other sense: reach)
- `site/content` 54223ae43f2c5cc8: "Surface" here is the physical surface of the part that the probe touches, not zero-thickness CAD face geometry; 表面 is right and 曲面 would wrongly say a modelled or curved surface. (other sense: surface)
- `site/content` 5b139e02df4f3f47: jaws: these are the spinning jaws of a lathe chuck, which are 卡爪 in Chinese; 钳口 means vise jaws and would be wrong here. (other sense: jaws)
- `site/content` f5eed098e6576b1d: part: here the name of the parting-off operation (切断), not a workpiece; gauge: the form gauge is a turning tool that cuts the form (成形车刀), not a measuring gauge (量规). (other sense: part, gauge)
- `site/content` e0adc89de4125fa5: gauge: the form gauge is a turning tool with cutting speed and feed (成形车刀), not a measuring gauge (量规). (other sense: gauge)
- `site/content` 480bc88d36c2a633: "stock to leave" is the finishing allowance (加工余量) and "stock to remove" is material to cut away (材料), not the raw block or bar; 毛坯 would be wrong. (other sense: stock)
- `site/content` 33cf44bf810836a8: "stock to leave" is the allowance (加工余量) and "stock to remove" is material to cut away (材料), not the raw block or bar; 毛坯 would be wrong. (other sense: stock)
- `site/content` c52e74bf06f6b4ec: "to part", "parting plane" and "parting" are the cut-off operation (切断), a verb, not the finished piece; 零件 would be wrong. (other sense: part)
- `site/content` c66c95d7cfbb422f: "solid metal" is an adjective here: uncut, full material on the axis with no hole, correctly 实心金属; 实体 means a closed CAD volume body and would be the wrong sense. (other sense: solid)
- `site/content` 8016cee10cd9f7fc: 'body' here is the section of the tool holder above its nose: 刀体 means the body of the cutting tool itself (the wrong part) and 实体 means a solid model object, so 刀柄本体 is the correct wording. (other sense: body)
- `site/content` 68ab599085c902de: peck: here the Q step of a tapping cycle, not drilling, so 啄钻/深孔钻削 (drilling) and 排屑 (chip clearing, the opposite of chip breaking) are wrong; 啄式进给 is right. chip: only part of 'chip-break', whose fixed Chinese term is 断屑 (屑 = chip); 切屑 does not fit in it. tap: here the tapping operation/cycle (攻丝), (other sense: peck, chip, tap)
- `site/content` ea047c6fdb7bcfc5: WEAR is the literal keyword of the post-processor record, not the word 'wear' in prose; it must stay in English as typed, and the translation keeps it both times. (other sense: wear)
- `site/content` a302914fc376e810: "setups" occurs only inside the app field name "Between setups", which stays in English like the option "Continue"; the sentence has no other use of the term. (other sense: setup)
- `site/content` 01fac2f3703a7b34: Here 'flutes' is the fluted cutting portion of the tool, next to shank and holder, not the number of flutes; 刃数 (flute count) would be wrong, 刃部 is correct. (other sense: flutes)
- `site/content` 1c0bf4e02d1f8bd9: 'holder body' is the physical body of the tool holder, correctly 刀柄本体; 刀体 is the body of the cutting tool itself and 实体 is a CAD solid, so both have the wrong sense here. (other sense: body)
- `site/content` 4f07c066e2a3126e: 'treated as zero' is the numeric value zero (an amount of remaining stock), not a reference point; 零点 would be wrong. (other sense: zero)
- `site/content` 9c9a20070cce2e17: 'Setup > Stock' is the name of an app page and stays in English; the segment has no other use of 'setup'. (other sense: setup)
- `site/content` 8cd6fc15614b24af: "tool" occurs only inside "tool holder", whose standard Chinese term is 刀柄; 刀具 means the cutting tool itself and would name the wrong object. (other sense: tool)
- `site/content` 6f5246b5753700a5: 'Wire cut' is a wire EDM cut, in Chinese 切割 (as in 线切割); 切削/切除 mean chip cutting or removal of material by a cutting tool and are the wrong technical sense here. (other sense: cut)
- `site/content` b88ddbaec3b11ced: 'cutting part' is the cutting portion of a tool (切削部分), not a workpiece; 零件 would be wrong here. (other sense: part)
- `site/content` 92ad4e6f58724899: 'solid tool' is a one-piece tool such as solid carbide (整体式刀具), not a closed volume body; 实体 would be wrong here. (other sense: solid)
- `site/content` cb56936ecb42a1f2: 'round' is the adjective here (a circular bore), correctly 圆形内孔; 圆角 means a fillet and would be wrong. (other sense: round)
- `site/content` b5a391a3d6e9a848: 'bar' is the boring bar (a tool), correctly 镗刀, not bar stock (棒料/圆钢); 'round' is the adjective for a circular bore, correctly 圆形内孔, not a fillet (圆角). (other sense: bar, round)
- `site/content` c69254ba8b81b9fa: These are chuck jaws gripping outside or inside a bore; the correct word is 卡爪, while 钳口 means vise jaws. (other sense: jaws)
- `site/content` 7a22e36c370e3a0d: Stepped jaws of a chuck (the text names the chuck's face); the correct word is 卡爪, while 钳口 means vise jaws. (other sense: jaws)
- `site/content` 7939dae14cc04a2f: Hole pitch is the spacing of the grid holes in a plate, 孔间距; 螺距 (thread pitch) and 齿距 (tooth pitch) have the wrong sense. (other sense: pitch)
- `site/content` ddd1a197cbbc5645: Lathe chuck jaws that turn with the part are 卡盘卡爪; 钳口 means vise jaws and would be wrong here. (other sense: jaws)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 1042 uses, 874 ok, 166 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 13983 uses, 12382 ok, 1588 other sense, 13 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 95 | 412 | 3037433 | 3567153 | 870089 | 21.21 | 82 |
| glossary | 67 | 268 | 336539 | 828707 | 54917 | 3.96 | 9 |
| read1 | 95 | 380 | 2010579 | 2647417 | 132751 | 19.27 | 20 |
| read2 | 95 | 380 | 1952498 | 2626899 | 102864 | 18.20 | 17 |
| retry | 12 | 48 | 98209 | 190880 | 13502 | 0.55 | 2 |
| read 3 | 41 | 82 | 1088796 | 26609 | 73159 | 10.18 | 11 |
| read 3, test and reread | 5 | 10 | 116901 | 3245 | 12665 | 1.19 | 1 |

Wall time without read 3: 2026-12-23 08:36 PST to 2026-12-23 09:31 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `322142d5cf` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 203 segments that were
new or changed (201 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was, but for renamed app labels (see below).

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 42 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 203 segments | 0 / 3 / 2 / 2 |
| 3, 42 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class B:

- `5110f30f`: "Still in solid" was rendered as a CAD solid body; it means uncut material remains under the tool's core.
- `48cae51c`: "Fitted one time" read as "only within one operation"; it means fitted once and not again.
- `8c4f01fb`: Read as milling the vise's own seat face; the earlier setup faces the seat side of the stock.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 1044 uses, 876 ok, 166 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 14436 uses, 12757 ok, 1636 other sense, 43 violations.
- Violations in the segments of this run: 0.

Open for a native reader: Spot drill is 中心钻 (glossary), which is a centre drill. Drafted is 草稿 and 草拟.

CamCraft's Chinese catalogue changed since the last build: "Setup" is now 装夹, and it has no word for "Setups" and "Create first setup", which the app then
shows in English. So the label, and only the label, changed in 10 paragraphs whose English did not. One stored text (`43515523`) had the old label
spelled out and now has the key.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/zh-CN.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/zh-CN.md`, and the user-guide pages were rebuilt from `485ba2026f`.

No correction came out of the meaning read; pages were rebuilt at `485ba2026f` and checked.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 1055 uses, 885 ok, 168 declared another sense, 2 violations.

This is not a native review. Tokens and time were not recorded.
