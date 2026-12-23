---
issue: 590
summary: "wire EDM machine limits are data: one file per model in `machines/wire-edm/` (travel X Y Z U V, standard and optional taper, the Sodick thickness formula), each value with document and printed page or written as no source found; not in `data/ncfacts`, which holds control facts; the taper check waits for inputs that nc-lint does not have (CamCraftLabs#1086)"
---

## CamCraftLabs#590 - wire EDM machine limits as data

**Decided.** The machine limits that `590-wedm-limits-sources.md` (CamCraftLabs#741) lists are now data: one TOML file per model in `machines/wire-edm/`, 41 files. The reader and its checks are `crates/nc-lint/src/wire_limits.rs`; `crates/nc-lint/tests/wire_limits.rs` loads every file and holds the values to their pages.

A file has the five axes (`x`, `y`, `z`, `u`, `v`) and a `taper` table. Every axis is written: as `value` (the length of travel), as `plus_minus` (the travel each way, when the page gives it that way), or as `no_source` with what was searched. `taper.standard` is the angle of the machine as delivered (one entry per part height that the page gives) or `taper.standard_no_source`; `taper.other` holds the angles that need a named setup (a kit, a nozzle, larger guides); `taper.formula` holds the Sodick limit by part thickness. Each value names a document of the file's `[documents]` (title, edition, `kind = "manual"` or `"maker-spec"`) and the printed page; `pdf_page` where it differs. The loader refuses a value with no document or page, an axis or a standard taper that is left out, a document that the file does not list, an angle outside 0 to 90 deg, and a text that looks like a file name or a path.

**Why this place.** The repo's own docs send machine facts to machine files: `docs/ncfacts-contributing.md` says that a machine's own travel is a machine fact, not a control fact, and goes in a machine file such as `machines/tormach-770mx.toml`, not in `data/ncfacts`. `data/ncfacts` keys a fact by control; one control (the ROBOFIL NC) runs machines with 10 deg and 30 deg tapers, so a machine limit there would need the model in `qualifier`, which `docs/ncfacts.md` leaves out on purpose. The limits are in a folder of their own, not beside `tormach-770mx.toml`, because the files in `machines/` are nc-sim machines: nc-sim's reader requires a spindle, feeds and a tool changer, which a wire machine does not have, and its tests list `machines/*.toml`. One file per model follows `docs/layout.md`: two PRs that add models merge with no conflict.

**Sources.** The values of the manuals are those of `590-wedm-limits-sources.md`, section 2, with the same pages; two were opened again for this PR (Sodick Mark 21/25 p. 8-2, ROBOFIL maintenance manual p. 6.17). The LN1W/LN2W formula is on pp. 64 and 65 of its manual, which give the same 0.800 in offset as the Mark 21/25 manual. New in this PR, from the makers' own documents (`kind = "maker-spec"`), read for this PR:

| Models | Document | Page |
|---|---|---|
| Sodick AQ750L, AQ750LH, AQ900L, AQ1200L, AQ1500L | Sodick large format wire EDM brochure, English (Sodick Europe; no edition printed) | 7 |
| Mitsubishi Electric MV1200R, MV2400R, MV2400R Z+, MV4800R | MV-R Connect brochure, Art. No. 754141, 12.12.2025 | 67 (PDF 34) |
| FANUC ROBOCUT alpha-C400iC, C600iC, C800iC | catalogue RCUT-CiC(E)-07, 2026.6 | specifications page, no printed number (PDF 7) |
| AgieCharmilles CUT P 350, CUT P 600 | technical specifications, 10/2026 | no printed number (PDF 2) |
| Agiecut Classic 2, Classic 3 | C2.1 Technical data, 06.2002 | 4 |

A maker's sheet gives the model as sold; a used machine can be an older build or carry options, so the `kind` tells a later check which it reads.

**Still no source found**, written as `no_source` in the files: the X, Y, Z and V travel of every Sodick Mark 21/25 and LN model, and the U travel of the LN models; all travels of the ROBOFIL 240, 440, 240SL, 440SL, 240cc, 440cc, 380, X90 and FI X40; the standard taper of the 240SL, 440SL, 240cc, 440cc, 380, X90 and FI X40.

**Taper check: not in this PR.** A check that a program's taper fits the machine needs three inputs: the machine model, the part thickness and the guides or nozzles fitted. `nc-lint lint` takes a control (`--control`) or a rule file (`--rules`) and the program, nothing else; the program does not say the model, and the thickness only sometimes. So the check waits for those inputs, which CamCraftLabs#1086 asks for. No input was invented here.

**Dropped.**
- The limits in `data/ncfacts`, with the model in `qualifier`: see "Why this place".
- The limits in `data/support/machines.toml`: that file is generated from CamCraft's machine files and says so; a hand-written value would be lost at the next run.
- A full stroke computed from "per side" or "+/-" values: the file keeps the number the page prints, and `Axis::stroke()` doubles it when asked.
- Filling a "no source found" from a book's general guidance (the books of section 3 of the first file): a book does not override, or stand in for, a machine's own manual.

**Cost to change.** A new model is one file. A new kind of limit (for example a largest part weight) is a field in `wire_limits.rs` and its check. Moving the files is a path in the reader and its test.
