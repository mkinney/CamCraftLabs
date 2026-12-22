<!-- provenance: record of the Simplified Chinese final pass of the user-guide pilot (CamCraftLabs#923); our own text. -->
# Simplified Chinese pilot: how it was made, and the final pass

**Machine translation, not natively reviewed.** Every zh-CN page carries the banner and the notice that no native speaker has read it. The glossary rows of zh-CN come from the book, termbase and catalogue passes of #593/#756, not from a review of this pilot.

## Passes

1. **Draft:** Claude Sonnet 5.5 answered the job files of tools/docs-i18n for CamCraft `docs/user-guide` at
   `15430b2b83` (CamCraftLabs#773); the pages are built at the pilot's commit `1a74f4d42a`. `apply` checked and
   stored the answers.
2. **Meaning review:** the local open model (Qwen4, `qwen4-35b-a3b-nibbler`, the local model of the machine that did
   the work) read every segment against the English (numbers, lost or added facts, untranslated text), 2026-12-21,
   page by page in batches.
3. **Page review:** the same model read whole pages against the glossary (term consistency, fluency, keep-English
   terms). Passes 2 and 3 gave 62 flags on 58 segments.
4. **Final pass (Claude Opus 5.5):** each flag agreed, disagreed or partly, with a reason (table below); the agreed
   and partly-agreed corrections went through the tool: the segment was opened again (its memory line deleted), the
   corrected text was an answer to `plan`/`apply` with the same token, link and number checks as a draft, and `model`
   of such a segment is `claude-sonnet-5-5, claude-opus-5-5 final pass`; `reviewed` stays `no`. 28 segments were
   corrected.
5. **Correction after the PR review (Claude Opus 5.6, 2026-12-22):** the pass had made *plate* neutral in two segments
   only. Five more said 钢板 (steel plate) where the page names no material: `e66ce275`, `d40cdfbd` and `a2b31a73`
   (solidcraft-camcraft-mcp), `334b2957` and `ea2929e5` (brother-hs70a-first-test). They went through `plan`/`apply`
   the same way, and their `model` ends with `claude-opus-5-6 review fix`. `334b2957` is one of the 28, so 32
   segments differ from the draft.

The review model is not a native speaker. Some of its batches collapsed into a placeholder answer; those batches were
asked again with a stricter prompt (zh-CN start-options batch 2 was clean on re-ask). Flags that name a segment the model could not check were dropped
before the final pass.

The pilot pages are built at the pilot's commit `1a74f4d42a` (as de, fr and ro). All their segments are in the
memory, so nothing is translated for that commit alone.

## Result

| | before the final pass | after |
|---|---:|---:|
| Flags of passes 2 and 3 | 62 flags | 23 agreed, 5 partly, 34 disagreed |
| Changed code, link, number or structure; page errors | 0 | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations (pilot commit `1a74f4d42a`) | 2 | **2** |

The two violations are the two of the draft check, kept and explained below; no correction of this pass removed or added one. Most disagreements are where the review model applied a glossary word of another sense (trim, sweep, solid, flutes, link, table, pitch) or asked for a translation of an app label that the catalogue keeps in English.

### The 2 remaining violations

| Term | Segment | Why it stands |
|---|---|---|
| `blind` | `187069b5` | a blind pocket: the glossary has only 盲孔 and 不通孔 (a blind hole); the page says 不通的凹槽 (a pocket that does not go through), which is the right word; forcing 孔 would call a pocket a hole |
| `wire` | `334b2957` | inside the operation name Wire Contour, which the page renders with the app catalogue word 线切割轮廓; the glossary word 电极丝 is the wire itself, not the operation name |

All of them are proposed, not applied, in [zh-CN-glossary-proposals.md](zh-CN-glossary-proposals.md).

## Terms the final pass set or confirmed

| Term | The word in the pages | Source |
|---|---|---|
| plate | 板 (neutral, for a plate whose material the text does not name); 钢板 stays on the agie-wire-edm page, which is about cold die steel | glossary row plate allows 板 (SolidCraft catalogue row); the source names no material (2 segments corrected by the pass, 5 after the PR review) |
| contour | the operation name **2D Contour** stays English as the app shows it; the heading now matches the label | not in `assets/i18n/zh-CN.toml`; declared as another sense of contour (as the ro pass did) |
| trim | 修刀 (a finishing, skim cut after the main cut) stays; the glossary word 修剪 is the CAD sense (cutting back to an intersection) | wire EDM fact of the ro and nl final passes |

## The 62 flags

Verdicts of the final pass; "reason" is its line. The agreed and partly-agreed ones are stored in the memory
(28 segments corrected; the disagreed ones keep the draft text, except that `d40cdfbd` got the neutral 板 after the PR review).

| # | page | segment | kind | verdict | reason |
|---:|---|---|---|---|---|
| 1 | agie-wire-edm | `dd74d35f` | untranslated | disagree | The labels follow the app catalogue: "Right" has the row 右, while "Left" is not in assets/i18n/zh-CN.toml, so the app shows it in English. Translating it as 左 would name a label the user does not see on screen. |
| 2 | agie-wire-edm | `cc6d3d1f` | added | agree | The English states the distance as a plain fact ("stay apart by more than"), with no "must", so 必须 adds an obligation. The descriptive form 间距保持大于 keeps "stay" and still reads correctly if the sentence is in a list of limits; the glossary words 侧壁, 粗加工 and 偏移 are unchanged. Judged from the segment alone, without the surrounding page. |
| 3 | solidcraft-camcraft-mcp | `05c7b3d3` | added | agree | The source names no material, and 钢板 says steel. The glossary row for plate also allows the neutral 板, which fits here. |
| 4 | solidcraft-camcraft-mcp | `ff47272f` | added | agree | The prompt specifies only units and dimensions, not steel, so 钢板 adds a material the user never asked for. The glossary's neutral 板 is correct, and the rest of the segment is unchanged. |
| 5 | solidcraft-camcraft-mcp | `404939d7` | lost | agree | The English names SolidCraft as the program in which the deliberate geometry change is saved, and the translation drops it. The reader needs it to know which app writes the `.sc` file; 'path' here is a file path (路径), so the other_sense declaration stays. |
| 6 | themes | `ffcc4632` | lost | agree | In the English, "under" governs all three items (the handle, its readout and the origin triads). The current text attaches the shadow only to the handle and lists the readout and triads as separate items. The glossary word 原点 is kept. |
| 7 | work-origin | `60da027b` | untranslated | disagree | "X / Y / Z origin" is not in assets/i18n/zh-CN.toml, so the app shows it in English and the label must stay English. Close (关闭) and Set origin (设置原点) are catalogue rows, so the mix faithfully follows the catalogue. |
| 8 | work-origin | `993b7436` | untranslated | disagree | "Level" is not in assets/i18n/zh-CN.toml, so the app shows it in English and the label must stay English. "Origin not applied" is translated only because the catalogue has the row 原点未应用. |
| 9 | agie-wire-edm | `18ff8b96` | term | disagree | **rough** is the bold value of the role field in the machine editor. It is not in the zh-CN catalogue, so the app shows it in English. The glossary word 粗加工 applies to running text only. |
| 10 | agie-wire-edm | `35732026` | keep-english | partly | Dropped: this segment has no "角色为 **rough**", and its running-text rough is already 粗加工. Taken from the related flag 10: the bold cross-references name headings on this page, not app labels, so the two with a known translated heading now match it. The third reference, "Group two die openings in one plate", is translated too: the stored text, the page and the heading all read 在一块钢板上将两个凹模开口分组. |
| 11 | agie-wire-edm | `a45a6149` | consistency | disagree | 工件脚本 is right here: the piece is the Agie Piece object, and the glossary gives 工件 for the part being machined. The inconsistency is fixed in the other segment (flag 4). |
| 12 | agie-wire-edm | `ae977f00` | consistency | agree | The piece is the same Agie object that is called 工件 in "工件脚本", so 零件 is inconsistent. The English also says "the piece", not "the piece script", so 脚本 is dropped. |
| 13 | agie-wire-edm | `dd3c71d2` | term | disagree | In wire EDM a trim is a finishing (skim) cut after the main cut, so 修刀 is right. The glossary row 修剪 means cutting curves or surfaces back to an intersection, which would be false here. |
| 14 | agie-wire-edm | `5cd49491` | term | disagree | Trim 1 is the first finishing (skim) cut after the main cut, so 修刀 1 is right. 修剪 is the glossary word for cutting geometry back to an intersection. |
| 15 | agie-wire-edm | `2a39f312` | term | disagree | Trim 2 is the second finishing (skim) cut, so 修刀 2 is right. 修剪 is the geometry-editing sense. |
| 16 | agie-wire-edm | `ee148111` | term | disagree | Trim 3 is the third finishing (skim) cut, so 修刀 3 is right. 修剪 is the geometry-editing sense. |
| 17 | agie-wire-edm | `dd74d35f` | keep-english | disagree | The labels follow the app catalogue: Right is in it as 右, and Left is not, so the app shows Left in English. 右 is also bold in the segment, contrary to the note. |
| 18 | agie-wire-edm | `187069b5` | consistency | disagree | This segment contains none of the cross-references named in the note, so there is nothing to change here. The point is valid for the segments of flags 2 and 11 and is handled there. |
| 19 | agie-wire-edm | `869a79f6` | consistency | agree | "Select a die opening" refers to a heading on this page, not an app label, and that heading is translated as 选择凹模开口. The reference must match it so that the reader can find the section. |
| 20 | agie-wire-edm | `5ae587d2` | keep-english | disagree | **rough** is the bold value of the role field. It is not in the zh-CN catalogue, so the app shows it in English and it stays English. |
| 21 | agie-wire-edm | `a464299f` | keep-english | disagree | **rough** is the bold value of the role field. It is not in the zh-CN catalogue, so it stays English; 粗加工 is for running text. |
| 22 | agie-wire-edm | `c578256a` | fluency | agree | "交替横越零件行进" is awkward and loses the meaning that the travel direction alternates from pass to pass. The new text says this directly; the reviewer's own wording would still leave the direction out. |
| 23 | agie-wire-edm | `e2dd9276` | consistency | disagree | "Either original example" most naturally means examples created for this project, not the earliest ones, and 原创示例 says that. It is also the wording the note reports in most of the segments, so any alignment belongs in the segments that use 最初的. |
| 24 | agie-wire-edm | `83a8dd30` | fluency | agree | The current text says that the hole itself is perpendicular to the face. The English means that the approach from the hole to X−12.5 Y0, the middle of the face, is perpendicular to the face. |
| 25 | agie-wire-edm | `03177475` | consistency | disagree | Here pitch is the centre-to-centre spacing of the punches in a grid, so 间距 is right. The glossary words 螺距 and 齿距 mean thread and tooth pitch and would be false here; the segment already declares pitch in another sense. |
| 26 | brother-hs70a-first-test | `b2e1eda3` | fluency | partly | Taken: an offset is not itself a condition, so the sentence now says the offset corresponds to the example condition. Dropped: the change to 偏置, because the glossary gives 偏移 for the offset distance, which is the sense here. |
| 27 | brother-hs70a-first-test | `2e431e81` | fluency | agree | The last sentence is a warning and reads as clipped without a conditional; 若使用……将不正确 states it clearly with the same meaning. |
| 28 | brother-hs70a-first-test | `334b2957` | fluency | partly | Taken: 侧为凸模 does not read as a setting. Dropped: 电极丝在凸模一侧, because the source names the Side option set to Punch, not a wire position; the text now says that the option is set to that value. |
| 29 | brother-hs70a-first-test | `5e9fdd99` | consistency | disagree | This segment already uses the correct unit µm, exactly as in the English source. The differing spelling (um) is in another segment, so there is nothing to correct here. |
| 30 | brother-hs70a-first-test | `e76696f3` | fluency | agree | 保持加工电源……和水关闭 is awkward and could be misread as keeping the machining power on. 处于关闭状态 makes it clear that both are off, which matters for safety. |
| 31 | brother-hs70a-first-test | `b55000f6` | fluency | partly | Taken: 选用 fits choosing a condition from a table better than 使用. Dropped: 较平缓, which suggests a gradual slope; 温和 renders gentle correctly and (低功率) explains it. |
| 32 | contour-whole-model | `13b9e1be` | consistency | agree | 2D Contour is the operation name. It is not in the zh-CN catalogue, so the app shows it in English, and the heading should match the label **2D Contour** in the text below it. |
| 33 | contour-whole-model | `dc95eb1f` | keep-english | disagree | **2D Contour** is a bold app label that is not in assets/i18n/zh-CN.toml, so it stays English as on screen. The glossary row contour = 轮廓铣削/轮廓 applies to running text, where this segment already uses 轮廓; the inconsistency is fixed in the heading (flag 1). |
| 34 | contour-whole-model | `81d2c6f6` | fluency | agree | "没有刀具可以避开零件的层面" can be read as "no tool can avoid the part's level". The source says there is no level where the tool can stand clear of the part. |
| 35 | contour-whole-model | `b9ea78c9` | term | disagree | The glossary row sweep = 扫掠 is the CAD operation that moves a profile along a path to make a solid. Here "sweeps" are the areas the tool passes over around each outline, so 扫过区域 is correct and the other_sense declaration stays. |
| 36 | contour-whole-model | `5afdb394` | term | disagree | The glossary row solid = 实体 means a closed volume body. Here "solid part material" means material that is not hollow or open, so 实心 is correct and the other_sense declaration stays. |
| 37 | contour-whole-model | `5afdb394` | fluency | agree | "按名称在该处停止" is a literal rendering that makes no sense in Chinese. The source means that the contour stops there and the note names the case, which also fits the next sentence ("gives no such note"). |
| 38 | solidcraft-camcraft-mcp | `d40cdfbd` | term | disagree | "Break-through" here is the drill's exit through the far face (the extra depth past the bottom), not the glossary's "through" (through hole or through-all extent: 通孔 / 切穿 / 贯穿). 穿透 is correct, natural Chinese for it, and forcing 通孔 would change the meaning. |
| 39 | solidcraft-camcraft-mcp | `2470d2e4` | term | disagree | The glossary row link = 连接 is the CAM sense, a non-cutting connection move between passes. A model linked to a source file is 链接 in Chinese software usage, while 连接 would read as a connection and clash with `--connect` in the same segment. The segment already declares the other sense. |
| 40 | solidcraft-camcraft-mcp | `76b4dbfe` | term | disagree | The heading is about the file link between the model and its source file, for which 链接 is the standard word. 连接 is the glossary's word for the CAM connection move and would suggest a network connection here. |
| 41 | solidcraft-camcraft-mcp | `b9ceeb6c` | term | disagree | `set_model_link` records a link to a file, so 显式链接 and 设置链接 are right. The glossary's 连接 is for non-cutting connection moves, and the segment already declares link in another sense. |
| 42 | solidcraft-camcraft-mcp | `94bb5b58` | term | disagree | "Linked files" are file links, so 已链接的文件 is correct, and 已连接的文件 would be wrong in Chinese software usage. The text stays; only the missing "link" is added to the other-sense declaration. |
| 43 | solidcraft-camcraft-mcp | `66c43cae` | term | disagree | The watcher monitors linked model files, so 窗口链接监视器 is correct. 窗口连接监视器 would read as a monitor of window connections, and the glossary's 连接 covers the CAM connection move. |
| 44 | solidcraft-camcraft-mcp | `ccb0ae09` | fluency | disagree | The reviewer is right that 旋转 means rotation, but **Undo Turn** is an app label and the catalogue row is "Undo Turn: 撤销旋转", so the page must show what the app shows on screen. The error belongs in the app catalogue (for example 撤销本轮), not in this segment. |
| 45 | start-options | `4169a560` | term | disagree | The segment means a data table of command-line options in a source file, not the machine table; the glossary word 工作台 (machine worktable) would be false here. 选项表 / 该表 is correct, and the segment already declares "table" in another sense. |
| 46 | start-options | `4f231010` | fluency | agree | The source says Save As writes the user's own copy; 写出自己的副本 has the program as its subject, so 自己 reads as the program's own copy. 保存为你自己的副本 names the owner clearly. |
| 47 | themes | `8b46a375` | fluency | agree | With 的 after 视图立方体, the phrase can be read as the face itself plus the outline of the button only. Dropping it makes 轮廓 cover both the cube face and the nav button, as in the English; 轮廓, 视图 and 面 still match the glossary. |
| 48 | themes | `4166ef8c` | term | disagree | The glossary row 'flutes: number of cutting edges (helical grooves) of a cutter; use: 刃数' means a count. Here flutes is the fluted cutting portion of the 3D tool preview, so 刃数 would be false; the segment correctly declares the other sense. |
| 49 | themes | `5de74a81` | term | disagree | The note quotes a different text (控件和功能区单元格的圆角半径); this segment is only 'Range' = 范围, which is correct and contains no 'control'. The glossary rows for this page also have no 'control' row, and 控制器 would mean a machine controller, not a UI control. |
| 50 | vendor-fixtures | `60099b34` | fluency | agree | 「标签是……标签」 is repetitive and reads awkwardly; the new sentence says the same as the source, that the labels match the app. |
| 51 | vendor-fixtures | `0b89bdd9` | consistency | disagree | The mix follows the app: Units, Millimeters and Inches are not in the zh-CN catalogue, so they stay English on screen. The path 设置 > 毛坯 uses the glossary words for setup and stock, and translating the other three would show labels the app does not have. |
| 52 | vendor-fixtures | `30a8b03c` | fluency | agree | 「其出现实例」 is not an established term and the long attributive is hard to read. The new text uses 实例（occurrence） in a conditional sentence and also fixes the spacing around #6707. |
| 53 | vendor-fixtures | `a2170fcf` | keep-english | disagree | Turn X+ / X- / Y+ / Y- / Z+ / Z- is not in the zh-CN catalogue, so the app shows it in English. The labels it is compared with (Tilt about X (roll), Apply, Align WCS (3-2-1)) are in the catalogue and show their catalogue words. |
| 54 | vendor-fixtures | `43515523` | consistency | disagree | The translated labels are exact catalogue rows: 绕 X 倾斜（滚转）, 绕 Y 倾斜（俯仰）, 绕 Z 旋转（偏航）, 应用 and 对齐工件坐标系（3-2-1）. The labels left in English elsewhere on the page are not in the catalogue, so the difference follows the app. |
| 55 | vendor-fixtures | `9383013a` | fluency | agree | 「它不被加工」 is a stiff passive. The first sentence is corrected too, because 「夹具会对刀路进行干涉检查」 makes the fixture the one doing the checking. |
| 56 | vendor-fixtures | `d5b1bb3e` | fluency | agree | 「在其行上」 is a literal rendering of "on its row"; 「在该夹具所在行」 is natural and clear. |
| 57 | vendor-fixtures | `06da20ae` | fluency | agree | 「其所在的夹具面」 does not say that the part's face or vertex sits on the fixture face or vertex, which is the point of the mate. |
| 58 | vendor-fixtures | `7657b2db` | fluency | partly | Taken: 「拒绝使零件进入夹具内部的放置」 is an awkward collocation. Dropped: the proposed 「定位方式」, because the source refuses a specific placement, not a method of locating. |
| 59 | vendor-fixtures | `f5e7feb0` | fluency | agree | 「询问」 has no object, so the reader is not told what is asked; the new text says that CamCraft first asks whether to replace the entry. |
| 60 | work-origin | `c7fade81` | fluency | agree | “它是程序称为 X0 Y0 Z0 的点” is a calque of the English and reads awkwardly; “程序将其称为 X0 Y0 Z0” is natural Chinese with the same meaning. The rest of the segment is unchanged. |
| 61 | work-origin | `60da027b` | keep-english | disagree | “X / Y / Z origin” is not in the zh-CN app catalogue, so the app shows it in English and the label stays English. “Set origin” (设置原点) and “Close” (关闭) are in the catalogue, so the mix faithfully follows the screen. |
| 62 | work-origin | `993b7436` | keep-english | disagree | “Level” is not in the zh-CN app catalogue, so the app shows it in English and the bold label stays English. It is also a button that applies an action, not the “Z level” of item 12, so “Z 层/层级” would not match the screen. |


## Questions for a native reader

- Whether 不通的凹槽 is the standard word for a blind pocket, or a native reader prefers 盲腔; the glossary has only words for a blind hole.
- Whether 修刀 is the shop word for a wire EDM trim (finishing pass); the glossary has only the CAD sense 修剪.

## Meaning check after the merge (2026-12-22)

All 451 segments were read again against the English, for changed meaning only, by a Claude agent that had no part in
the passes above. 18 segments were corrected. The ones that touch an instruction:

- Agie: set the option when the setup *holds* the released slug; the page said only that the slug is in it.
- Agie: a catcher alone still lets the offcut move (*仍可能移位*); *仍可移动* can read as a permission.

The corrected segments have `claude-opus-5-6 review fix` in `model`; `reviewed` stays `no`. The check now reports 0 glossary
violations. No longer reported: `187069b5` (blind), `334b2957` (wire). `data/glossary` is unchanged. This is not a native review.
