## CamCraftLabs#2 - ncfacts full export, batch 6/7

**Decided.** Export the verified facts of 13 controls: eight Okuma controls (`okuma-osp-e100l`, `okuma-osp-e100m`, `okuma-osp-p200l`, `okuma-osp-p200m`, `okuma-osp-p300`, `okuma-osp-u100l`, `okuma-osp5000l-g`, `okuma-osp5020m`), `planetcnc`, `prototrak`, `renishaw-okuma`, `richauto` and `ruida-rdc6445g`. That is 15314 facts from 25 sources, under the pilot audit rules unchanged. `renishaw-okuma` exports nothing (see clean room). Counts per control and per reason are in [`docs/ncfacts-audit/batch-6.md`](../ncfacts-audit/batch-6.md) and pinned in `crates/ncfacts/tests/data_batch_6.rs`.

**Sources.** Every exported source has a public title from its cover. The Okuma manuals are cited by title, publication number and the printed edition and date. Seven Okuma manuals are scanned copies: the five OSP-U100L manuals, the OSP5000L-G programming manual and the three OSP5020M manuals. Their titles come from the cover text in the library's OCR layer and carry a note. The OSP5020M manuals print an edition but no date. The PlanetCNC sources are six CNC.Zone wiki pages (PlanetCNC TNG). They are cited by page title, and `pdf_page` there is 1, or the index of the page part that was read. The two ProtoTRAK manuals are cited by P/N and version. The SMX copy is the UK distributor's (XYZ Machine Tools) edition and says so in a note. The RichAuto A1X manual and the RuiDa RDC6445G/S manual print no part number or edition. They are kept under their cover titles with a note. No source was held out.

**Clean room.** One whole source was dropped: the probe vendor's tool-setting probe software manual for Okuma controls, which is the only source of `renishaw-okuma` (106 facts). The Okuma programming manuals have no separate measuring chapters. So the gauging content was dropped by subject (182 facts):

- the in-process and post-process gauging data variables (`VXM*`, `VEX*`, `VIMDX`/`VIMDZ`, `VCEJM`, `VCNGC`, `VMCN`, `VTLNG`, and the OSP5000L-G gauging `VDIN[801-832]` inputs);
- the gauging judgement and number variables used to print measured results (`VOK1`, `VOK2`, `VNUM`);
- `VSPSB`, the spec code that reports which OEM measuring maker-subprogram packages are installed;
- the gauging data-transfer M-codes (E100L `M17`/`M18`, P200L `M17`);
- the two P300 gauging-option alarms.

These follow batch 4: values that measuring functions write or read are dropped with them. Kept as control behaviour:

- Okuma `G31` skip, the lathe `G30` skip cycle with its feedrate parameters, and `G22` torque skip;
- the skip and sensor-contact position variables (`VSKP*`, `VSAP*`, `VSCC*`, `VSN*`);
- the touch-sensor and touch-setter M-codes, tool breakage detection `G194`/`G195`, and the laser interferometer M-codes;
- PlanetCNC `G31`/`G38.x` and its probe settings;
- the RichAuto tool-sensor (C.A.D.) settings and Ruida contact focus.

No exported fact names a probe vendor.

**Judgement calls.** The lathe `G30` is printed as a "skip cycle", but the alarm lists call it the gauging cycle. It was kept as the control's own skip move, like Haas `G31`/`G36` in batch 4. Only the data variables of the gauging options were dropped. The touch-setter and sensor M-codes only drive hardware (advance, retract, air blow, interlock), so they stay. The gauging data-transfer M-codes only request measured data, so they were dropped. 93 flagged fields were reworded (55 notes, 38 objects; a fact can be flagged in both fields, so the audit table counts facts in one column and fields in the others) and none dropped. Most were reserved address lists, alarm-code tables and two-unit ranges. Address lists were regrouped or sorted, and two-unit ranges keep the metric value only. Long ordered lists (PlanetCNC execution stages, slope-machining statements) became a count with an unordered set. 1041 bulk alarm/message facts are held out, because none of these controls has open documentation. They are listed by key and page in [`batch-6-held.md`](../ncfacts-audit/batch-6-held.md).

**Alarm numbers.** Two sources are Alarm & Error Lists (P300 and U100L), and other Okuma manuals give the alarm for a rule. The held-out section keeps complete alarm lists out of `data/`, so the alarm number was removed from about 300 notes and objects of the eight Okuma controls, and the control behaviour was kept ("raises an alarm"). Six facts whose subject is an alarm number were held out (P300 1, U100L 5). Holding out every fact of the two alarm-list sources was considered. It was not chosen, because 294 facts state real G-code and word rules once the number is gone. If the owner answers "drop G30" on the open question, the `G30` gauging-cycle subjects go with it: `CD`, `CL`, `D`, `L` on P300 and U100L, and the `G30` feed parameters.

**Dropped.** Dropping the Okuma `G30` skip cycle was considered. It was not chosen, because it is a built-in skip G-code, and the brief keeps those. Dropping the touch-setter M-codes with the gauging variables was considered. It was not chosen, because they carry no measured data. Holding out the RichAuto and RuiDa manuals for lack of a part number was considered. It was not chosen, because both print a clear cover title and maker, as with the CNC46208 lathe manual in batch 2.

**Cost to change.** Each choice is one line in the batch's private decision inputs. A re-run of the export rewrites `data/ncfacts/<control>.jsonl` and the pinned counts. Dropping `G30` and the sensor variables, or re-admitting the gauging variables or the bulk lists, means re-running the batch and updating `data_batch_6.rs`.
