---
issue: 1086
summary: "`nc-lint lint` and its web page compare the largest programmed taper of a wire EDM program with the limit of one machine; machine, part thickness and setup are all needed, else the check is skipped with a note; over the limit is an error with document and page; what the sources or the program do not settle is a warning, never a silent pass; machine files get `taper_word`"
---

## CamCraftLabs#1086 - wire EDM taper check

**Decided.**

- **Three inputs, all needed**: `--machine`, `--thickness`, `--setup`. With one missing there is one note (`WIRE-TAPER`) that names it, and no comparison. No default setup: the standard angle would be the safe guess, but a program for the 45 deg kit would then fail for a reason that the user did not give.
- **A setup is named by its first whole words**, and must match exactly one setup of the machine; `standard` is the machine as delivered. A match anywhere in the text was dropped: `standard guides` is in the middle of the AQ400L entry for the 10 mm nozzle, and would have raised the limit from 10 to 15 deg.
- **Over the limit is an error (exit 1).** An angle that could not be compared is a warning (exit 0), and `docs/wire-taper-check.md` says that a warning is not a pass. An angle within the limit gives no finding; a line on stderr says what was compared.
- **An angle at a part height holds up to that height.** For a part between two heights the entry of the taller one is used, which can refuse an angle that the machine would just reach. For a part over the tallest height, an angle over that entry is an error and a smaller one is a warning.
- **The Sodick formula and the nozzle both limit**; the smaller one counts. Where no source gives the U travel (AQ400L, AQ600L, AD360L), no angle is passed.
- **`taper_word` in a machine file** says how a program gives the angle: `robofil-t` (`T`), `robofil-a` (`A` of the ROBOFIL 190 to 510P, three implied decimals) or `sodick-a` (`A`). It is set only where `control` is. A machine without it gets a warning, not a guess.
- **The angle word is read by its own reader** (`wire_taper/words.rs`), not by the lint tokenizer. That one stops a block at the first two-letter name, so `TP0.5 TN0 G51 A12.` would lose its angle.
- **No decimal point**: on the T and Sodick controls we have no source for the scale of an angle written so. An implied decimal point only makes it smaller, so whole degrees is the largest reading. Within the limit on that reading is within it; over the limit is a warning.
- **A lean that no angle word gives is a warning**, by the facts of `data/ncfacts` for the control: U and V, `K` and `L` of an arc (T controls), `G32`, `G48` and `G49` (ROBOFIL 190 to 510P), `G74`, `G141` and `G142` (Sodick). A letter with another meaning in its block does not count: `V` of `G13`, `K` beside `R`, `L` of `M98` or a macro call, `L` of `M99` in a block that does not move. In an arc block with `M99`, `L` can be the repeat count or the other centre, and gets the warning. `G48` on the T controls is the corner rounding and does not count.
- **The web page links `nc-lint`** (a crate of this workspace; no new outside dependency) beside `camcraft-nclint`. The machine files go into the binary through `build.rs`, so a new machine stays one new file.

**Why.** A check that knows only the control would pass `T40.` for a ROBOFIL 240 with the 6 mm nozzles in. A false pass costs more than a false warning, so each open point goes to a warning.

**Assumed, to be confirmed with the manual.** The ROBOFIL 240 and 440 are read as `robofil-t`. The programming manual behind the `T` facts (205 976 110) names the 240SL, 440SL, 240cc, 440cc, 380 and X90; that the plain 240 and 440 use the same word follows from CamCraftLabs#590 and #1086, which treat them as one control. If it is wrong, the check would find no `T` in such a program and say "no taper angle (T word)", not that the taper is fine.

**Dropped.**

- The lean of the wire in a corner. Only the `G29` and `G30` case has a source; it is a warning.
- Working out the lean from U and V moves (4-axis cutting). It needs the guide heights, which the program does not have.
- A failing exit code for a warning. `nc-lint lint` fails on errors only, for every rule.

**Cost to change.** A new model is a file with `taper_word`. A control with another word is a value of `TaperWord` and its cases in `words.rs`.
