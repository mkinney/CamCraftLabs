<!-- provenance: glossary changes proposed by the Simplified Chinese final pass (CamCraftLabs#923); our own text. -->
# Simplified Chinese: proposed glossary changes (not applied)

The final pass of the zh-CN pilot ([zh-CN-final-pass.md](zh-CN-final-pass.md)) found glossary rows that do not fit
Simplified Chinese in these pages. **None of them is applied**: `data/glossary` is unchanged. Someone who reads
Simplified Chinese decides each one; until then, the pages work around them as the "Now in the pages" column says.

| # | Term | Now in the glossary | Proposed | Why | Now in the pages |
|---:|---|---|---|---|---|
| 1 | `blind` | 盲孔, 不通孔 (a blind hole; the rows note the blind-hole sense) | add the adjective 盲 / 不通 for a blind pocket or slot | The Agie page refuses "a blind pocket" (不通的凹槽, a pocket that does not go through). 盲孔 and 不通孔 name a hole; asking for them made the de draft write "a pocket as a blind hole" (*Tasche als Sacklochbohrung*), which the de final pass removed. The ro pass proposes the same addition (item 6 of [ro-glossary-proposals.md](ro-glossary-proposals.md)). | 不通的凹槽 (1 violation, `187069b5`) |
| 2 | `trim` | 修剪 (cut curves or surfaces back to an intersection; the CAD sense) | add the wire EDM sense 修刀 (a finishing, skim cut after the main cut) | In the Agie pages a trim is one of the finishing passes after the main cut. 修剪 would tell the reader to cut geometry back to an intersection, which is false here. The ro and nl final passes settled the same fact for Romanian and Dutch. | 修刀, declared as another sense where the segment needs it |
| 3 | `threading` | the screw-thread senses (螺纹, 攻丝) | add the wire EDM sense 穿丝 (to thread the wire; the start hole is 穿丝孔) | The threading hole is the start hole the wire is threaded through; it is not a tapped hole. The pages use 穿丝孔 and declare threading as another sense. | 穿丝孔, other_sense |
| 4 | `contour`, `wire` (operation names) | contour: 轮廓铣削, 轮廓; wire: 电极丝 | add a note row: the app's operation names (2D Contour, Wire Contour) stay as the app shows them, and the segment declares them as another sense | The check enforces the glossary word inside the operation name, but the name is an app string shown as the catalogue gives it; 电极丝 inside "Wire Contour" would not match the screen. | **2D Contour** and **Wire Contour** as the app shows them (1 violation, `334b2957`) |
| 5 | `reach` | 可达范围 | add the drill sense 可达深度 | For a drill, reach is how deep it can go; 可达范围 can read as the area that a machine can get to. | 可达范围 (the glossary word) |
