## CamCraftLabs#278 - machinability: MACH-NEAR-TRAVEL, points off as the part nears the machine travel

**Decided.**

1. **Rule.** `MACH-NEAR-TRAVEL`, severity `costly`, fires only when a machine travel is given and the part fits it (MACH-TRAVEL does not fire). One finding per tight axis. It names the axis and the share, for example `X: 330 of 356 mm, 93%`.
2. **X and Y.** The part as modelled (Z up, the tool from the top), turned a quarter turn about Z when that uses less of the worse of X and Y (the finding then says so). Share = part size / travel, per axis.
3. **Z.** Share = (part height + `workholding_height` + `tool_length`) / Z travel, the issue's formula. The finding gives the room above the part (Z travel - part - workholding) and how much more, or less, that is than the tool and holder.
4. **Curve and threshold.** Points of one axis = costly weight (8) x (share - 0.7) / (1 - 0.7), clamped to 0..8: none up to 70 % of the axis, a straight line to the full weight at 100 %, and no more beyond (90 % gives 5.33). The threshold is the issue's own example ("from 70 % of the axis up to 100 %").
5. **Cap.** The rule's total is capped at twice its weight (16), the cap of every other rule (`repeat_cap`). The graded points replace the repeat-a-quarter sum for this rule only. A `Hit` carries `points: Option<f64>`; every other rule keeps `None` and scores as before.
6. **Settings.** `workholding_height` and `tool_length`, both 100 mm by default, in the CLI (`--workholding-height`, `--tool-length`), MCP (`workholding_height`, `tool_length`) and the page (two fields shown with their value, editable). Each takes 0 to 10000 mm.
7. **The defaults are round planning values, not sourced numbers.** No book in the library gave a typical vise height or tool-plus-holder length on the pages read: pages of Fitzpatrick 3rd ed. chs. 12, 21 and 24 and its index; Smith Vol. II ch. 3 (workholding); Smith Vol. I machine configuration pages. Machinery's Handbook was not searched. The page, the docs and the settings say "set yours". The defaults only move a score; they decide no G-code and no machine motion.
8. **Sources.** Fitzpatrick, *Machining and CNC Technology*, 3rd ed. (McGraw-Hill, 2014), p. 658: the work turned to suit the workholding or the work envelope space. p. 661: bolt-down when the work does not fit a vise, or to gain Z work envelope for a tall part. Smith, *CNC Machining Technology* Vol. II (Springer-Verlag, 1993), p. 125: clamp positions planned in the program to avoid tool crashes. All three pages were read in the library copies.
9. **Drawing.** The analysis carries `envelope` (travel, part as placed, turned, workholding, tool, Z used, Z room, shares, threshold, tight axes). The page draws one bar per axis inside the travel box, with the 70 % line dashed. Z stacks workholding, part and tool. A tight axis is drawn in the costly colour (`#e69f00`, the colour of the legend and the 3D view). CamCraftLabs#276 (the machine picker) has no drawing yet; this one is the envelope drawing it will fill.

**Why.** The owner asked on CamCraftLabs#278 for a score that falls as the part nears an axis, with Z room for the tool and workholding. A straight line from the threshold is the simplest curve that is 0 where the issue says it starts and the rule's full weight at the travel. It is also easy to state in the finding and in the docs.

**Dropped.**
- A quadratic or exponential curve: it adds a second constant with no source, and the issue names none.
- A step (full points past 70 %): a part at 71 % would lose as much as one at 99 %.
- `will_fail` when the tool does not fit in Z: the tool length is a default the user may not have set. The finding says "N mm short", and the points are the rule's full weight.
- Trying all six orientations for X and Y: the analysis assumes the tool from the top of the part as modelled. Laying the part on its side is a different setup, and MACH-SETUPS judges that.
- A separate rule for Z: the issue asks for one rule. One rule keeps the cap shared by the three axes.
- Sourced default vise and tool sizes: none found in the library (point 7).

**Cost to change.** The threshold is `near::THRESHOLD`; the curve is `near::points`. Both are pinned by `near::tests` and `tests/near_travel.rs`. The defaults are `settings::DEFAULT_WORKHOLDING` and `DEFAULT_TOOL_LENGTH`, plus the page's two `value="100"` fields and the docs table. A sourced default replaces them and its page goes into this file.
