## CamCraftLabs#33 - machinability: web research pass, new checks and the work material

**Status.** Labs work for CamCraftLabs#33 (the parent issue is closed; CamCraftLabs#220 waits for this pass). The brief for this pass says that the owner said yes to a web research pass on 2026-12-10, but no GitHub comment records it, so it is not quoted as a decision here. Points that need the owner are listed at the end. All web pages were read on 2026-12-10.

**Clean room.** Issue #33 says not to copy the rules, text, scores or pictures of commercial design-for-manufacturing services or CAD add-ins. This pass takes only numbers from service guides (a number is a fact, not a text), writes every text in our own words, and pairs each service number with a book page or a tool maker, never a service guide alone. No CAD add-in was read: SOLIDWORKS DFMXpress and similar were left out on purpose. No CAM vendor output and no Autodesk, HSMWorks or Fusion material was read.

### 1. What the online services check or recommend (milled parts)

Ten services; their numbers are facts noted here so that the rules can be compared. Pages:

- Hubs (Protolabs Network): How to design parts for CNC machining, https://www.hubs.com/knowledge-base/how-design-parts-cnc-machining/; 14 proven design tips to reduce the cost of CNC machining, https://www.hubs.com/knowledge-base/reducing-cnc-machining-costs-13-design-tips/
- Protolabs: Design Guidelines: CNC Milling, https://www.protolabs.com/services/cnc-machining/cnc-milling/design-guidelines/
- Xometry: 10 Tips to Improve Your CAD Designs for CNC Machining, https://www.xometry.com/resources/machining/10-tips-improve-cad-cnc-design/; Optimizing Internal Corner Radii, https://www.xometry.com/resources/machining/cnc-machining-optimizing-internal-corner-radii/; How to Avoid High Costs on Thin Walls, https://www.xometry.com/resources/machining/cnc-machining-thin-walls/; Manufacturing Standards, https://www.xometry.com/manufacturing-standards/
- Fictiv: CNC Machining Design Guide, https://www.fictiv.com/articles/cnc-machining-design-guide
- SendCutSend: CNC Machining Design Guidelines, https://sendcutsend.com/guidelines/cnc-machining/
- RapidDirect: CNC Machining Design Guideline, https://www.rapiddirect.com/blog/cnc-machining-design-guide/; Common CNC design mistakes, https://www.rapiddirect.com/blog/common-cnc-design-mistakes-guide/
- JLCCNC: CNC Machining Design Guideline, https://jlccnc.com/help/article/CNC-Machining-Design-Guideline
- Geomiq: CNC Machining Design Guide, https://geomiq.com/cnc-design-guide/
- eMachineShop: inside corner radius article (no numbers). Star Rapid could not be read (the site's certificate failed). PCBWay and Komacut had no milling guideline page.

Hubs and Protolabs are one company, so they count as one source when sources are counted.

| Topic | Where they agree | Where they differ |
|---|---|---|
| Inside corner radius | at least the tool radius; a little over it: +1 mm (Hubs, Geomiq), 130 % of the tool radius (Xometry, RapidDirect) | tied to depth: 1/3 of depth (Hubs, RapidDirect), 1/5 of wall height (SendCutSend), depth/10 + 0.5 mm (JLCCNC); fixed minimum 0.8 mm (Fictiv, RapidDirect), 1.59 mm (SendCutSend) |
| Cavity depth | 4 x width (Hubs, RapidDirect) | 3 to 5 x (Xometry), 5 x (JLCCNC); by material 15 x plastic, 10 x aluminium, 5 x steel tool diameters (Fictiv, RapidDirect) |
| Wall, metal | 0.8 mm recommended, 0.5 mm possible (Hubs, RapidDirect, JLCCNC, Geomiq); Xometry 0.794 mm | Protolabs 1.02 mm; Fictiv 0.25 mm; SendCutSend 1/8 of the height |
| Wall, plastic | 1.5 mm recommended, 1.0 mm possible (Hubs, Xometry, RapidDirect, JLCCNC, Geomiq) | Fictiv 0.5 mm; Protolabs 1.02 mm |
| Wall height to thickness | none | 10:1 (Xometry), 4:1 free-standing and 10:1 supported (SendCutSend), 3:1 (RapidDirect) |
| Hole depth | 4 x recommended, about 10 x at extra cost (Hubs, Xometry, Geomiq, RapidDirect) | 40 x possible (Hubs, Geomiq, RapidDirect); 12 x (Fictiv); 8 x up to 0.5 in, then 4 x (SendCutSend); about 6 x (Protolabs); 3 x (a RapidDirect page) |
| Thread length | up to 3 x diameter; 1.5 x holds (Hubs, RapidDirect, JLCCNC, Fictiv, Geomiq) | 2 x (Xometry) |
| Blind-hole room below a thread | 0.5 x diameter (Hubs cost page, Xometry, RapidDirect, JLCCNC) | 1.5 x diameter (Hubs design page, Geomiq) |
| Thread sizes | M2 to M12 and #2 (or 4-40) to 1/2 in (Protolabs, SendCutSend); do not model threads | thread mills from M6 (Hubs, Geomiq) |
| Finish, edges | 3.2 um Ra as machined (Xometry, Hubs, RapidDirect); edges deburred by default (Protolabs, Xometry, SendCutSend) | none |
| Setups | fewer setups cost less; 5-axis costs more | 3 to 4 rotations acceptable (Hubs); indexed 5-axis 160 %, continuous 200 % of 3-axis (Geomiq) |

Several service pages contradict themselves (a RapidDirect page gives 0.25 mm and 0.15 mm walls next to 0.8 mm; the Hubs size table and FAQ differ). These numbers were not used.

### 2. Each rule against the web

Each rule keeps its book citations; the web pages read for it are added after them in `source`, with the section heading and the date read in `pages` (a web page has no printed page). The table in `docs/machinability.md` lists them.

| Rule | Web sources (besides the books) | Result |
|---|---|---|
| MACH-SHARP-CORNER | Sandvik Coromant, milling inside corners; Xometry Tip #6 | agree; **suggestion changed** (section 3) |
| MACH-SMALL-RADIUS | Harvey Tool cutter list; Hubs, Internal corner radius | agree. `tool_min_radius` 1.0 stays: tool makers stock much smaller tools, so it is a shop default, not a limit |
| MACH-UNDERCUT | Harvey Performance, undercutting; Hubs, Undercuts | agree |
| MACH-SETUPS | Hubs; CNCCookbook; Protolabs | agree (fewer setups cost less); no source gives a re-clamp error to add |
| MACH-DEEP-NARROW | Sandvik Coromant (overhang over 4 x the tool diameter); Hubs, Cavities | 4 agrees (Sandvik, Hubs, RapidDirect; Harvey and Helical give 3 x as the usual length of cut) |
| MACH-DEEP-RADIUS | Mitsubishi Materials (deflection grows with the cube of the overhang); Sandvik; Harvey Tool | 4 agrees |
| MACH-THIN-WALL | Sandvik Coromant, thin deflecting walls; Zawada-Michalowska et al. (Lublin); Xometry | unchanged; disagreement (section 4) |
| MACH-SMALL-FEATURE | Harvey Tool; Protolabs (engraved text) | agree |
| MACH-THIN-CYL-WALL | Sandvik Coromant, thin deflecting walls | agree |
| MACH-HOLE-DEEP | Sandvik Coromant, drilling deeper than 3 x; Cutting Tool Engineering, deep holes | 3 agrees (peck past 3 x); the "about 8" in the text is a disagreement (section 4) |
| MACH-HOLE-SIZE | AmesWeb, ANSI B94.11M size series | agree |
| MACH-HOLE-FLAT-BOTTOM | Machinery's Handbook 31st ed. online, point angles; Harvey Performance, flat bottom tools | agree |
| MACH-HOLE-SLANTED | Sandvik Coromant, entry angles | agree in principle. Sandvik allows up to about 10 degrees (solid carbide) or 6 degrees (exchangeable tip) with reduced feed. That is one source, so no tolerance was added |

### 3. The one value that changed

**MACH-SHARP-CORNER suggestion.** Old: a radius "a little larger" than the tool's "(for example R3 for a 6 mm end mill)". New: "about 1.3 times the radius ... (for example R4 for a 6 mm end mill), so that the tool does not wrap the whole corner". Sources: Sandvik Coromant (milling inside corners: a cutter diameter no more than 1.5 times the corner radius, that is a corner radius of at least about 1.33 times the cutter radius) and Xometry Tip #6 (130 % of the cutter radius); RapidDirect gives the same 130 %. Two independent sources agree and disagree with the old example, in which the radius equals the tool radius. This is suggestion text, not a check limit; no test output changes.

### 4. Unresolved disagreements (left for the owner or a later pass)

1. **Gun drill "about 8 diameters"** (MACH-HOLE-DEEP text). Bralla p. 4.47 gives 8 as the practical limit of drilling. Tool makers (Cutting Tool Engineering with Allied Machine, Ceratizit) say long carbide drills with a pilot hole reach 12 to 20 x before a gun drill is needed; services say 10 x at extra cost and 40 x possible. Not changed: the book is cited and the web sources do not agree on one number.
2. **Wall height to thickness 12.** Sandvik and the Lublin paper use 15:1 for a thin wall; Xometry and SendCutSend give 10:1 (RapidDirect 3:1). The sources fall on both sides of 12. Not changed.
3. **`min_wall` 1.0 mm.** Four services give 0.8 mm for metal and Protolabs 1.02 mm; Hubs and Protolabs are one company; Fictiv says 0.25 mm. No tool maker or book gives a number. Not changed.
4. **Corner radius against depth.** 1/3 of depth (Hubs, RapidDirect), 1/5 of wall height (SendCutSend), depth/10 + 0.5 mm (JLCCNC). The check does not tie the corner radius to depth; MACH-DEEP-RADIUS covers deep small radii. Not added.
5. **Blind-hole room below a thread.** 0.5 x D (four services) against 1.5 x D (Hubs design page, Geomiq). MACH-THREAD uses thread pitches instead, from the tap chamfer lengths of the University of Pennsylvania guide (bottoming 1 to 1.5 threads, plug 3 to 5): costly under 1.5 pitches, note under 5.
6. **Thread depth.** Services say 3 x D at most (Xometry 2 x); OSG treats tapping past 1.5 x D as deep tapping; Nord-Lock gives 1 x D engagement in steel and 2 x D in aluminium. MACH-THREAD notes past 2 x and is costly past 3 x.
7. **Large threads.** Only a Kennametal search snippet spoke of a size above which a thread mill is preferred; no page was read in full. No check.
8. **Material cost factors.** Vendor blogs give material cost multipliers that disagree with each other. The score factor is our own (section 5), not taken from them.
9. **Gaps (no source found):** a slenderness ratio for a long thin part; a list of "simple" angles beyond the standard angle cutters; the error of re-clamping; the reach of a CMM probe; limits on depth to diameter in titanium or Inconel from a tool maker.

### 5. New checks (5 of the allowed 4 + 3)

All five have code, a book page and web sources in `rules.json`, and a test (a test part, or settings on the `clean` part where the input is not geometry).

| Rule | Topic | What it checks | Test |
|---|---|---|---|
| MACH-ODD-ANGLE | angles | plane face or hole axis more than 0.5 degree from every axis; note for a single tilt, costly for a compound angle; a single tilt of 30, 45 or 60 degrees on a plane is left out because a standard angle cutter cuts it (Machinery's Handbook 29th ed. p. 814). The finding names the setup: a sine plate or vise, angle plate, tilting table or 4th axis for one tilt; a compound sine plate, tilting rotary table, or 3+2 or 5-axis machine for a compound angle | part `compound_angle`; `odd_hole` |
| MACH-CLAMP | workholding | no two opposite plane faces facing apart that share a `min_grip` square (Boothroyd and Knight p. 426; Fitzpatrick pp. 659-661): soft jaws or a fixture | part `no_clamp` |
| MACH-THIN-PART | workholding | smallest size under `min_grip` (3 mm: MIT LEAP 1/8 in, LANG 3 mm; Mitee-Bite 1.5 mm with special grips): vacuum, tape or a fixture plate (Fitzpatrick p. 662; Tormach; DATRON) | part `thin_plate` |
| MACH-MATERIAL | material | rating under 100 % of B1112 (Bralla pp. 1.47-1.48; Rolled Alloys; Engineering ToolBox) | settings tests |
| MACH-THREAD | threads | see the docs; each finding names the standard tap that fits, or says that none does | settings tests |

**Threads are a setting.** A STEP file has no thread data, so the user names each thread (`--thread SPEC:DEPTH[:HOLE_DEPTH]`). The thread tables are in `data/machinability/threads.json`: Unified UNC, UNF and UNEF from Machinery's Handbook 29th ed. Table 2 (p. 1816), ISO metric with its first, second and third choice from Table 6 (p. 1919), and NPT and BSP pipe sizes from the Wikipedia tables (named in the file). Common = a coarse or fine size that shops keep; Less = UNEF, a fine or third-choice metric size, a constant-pitch size or a pipe thread (note); Special = a pitch that no series has for that size (costly, a thread mill or single-point thread). Left-hand: a note. Under 2 mm: costly (taps break; services start at M2 or #2).

### 6. The work material (default aluminium 6061)

**The material is an input, and when none is given it is aluminium 6061.** Settings, CLI (`--material`), MCP (`material`) and the web page all take it. `data/machinability/materials.json` has 19 materials: rating (per cent of B1112 steel) with its source, the ISO group (P, M, N, S, or plastic), and two limit factors.

- **Score factor:** 1 for a rating of 100 or more, falling in a straight line to `material_floor` (0.6 in the `rules.json` weights) at 0. Titanium 6Al-4V (21) gives 0.684. The floor is our own weighting: no source gives a number for it. The MACH-MATERIAL finding has no points of its own, so the material is not counted twice.
- **Plastics** have no rating on the B1112 scale, so their factor is 1. They make `min_wall` 1.5 times larger (services: 1.5 mm for plastic against 0.8 to 1.0 mm for metal) and `max_hole_ratio` 2/3 of the setting (Ensinger: holes in plastics beyond 2 x D need care).
- **Titanium** makes `min_wall` 1.5 times larger (RapidDirect, walls by material).
- Tough materials (ISO M and S groups) add a tapping note and make a blind thread over 2 x D costly (Cutting Tool Engineering; Sandvik).

### 7. Test parts and SolidCraft

`thin_plate`, `no_clamp` and `compound_angle` are written by `tools/step-reader/make_parts_plain2.py` (Python standard library), as `small_features` and `thin_tube` were. `make_parts_plain.py` now writes tilted planes too; the old parts come out byte-identical. SolidCraft headless could not be run in this session, so the three SolidCraft command scripts are written but have no stored output, and the three names are on `AWAITING_OUTPUT` in `crates/machinability/tests/solidcraft.rs`. The tilted sketch plane in `compound_angle.json` (`sketch.create` with an origin and a normal) is not yet checked against SolidCraft; the script says so.

### Needs the owner

- A GitHub record of the "yes" to this web research pass.
- Sections 4.1 to 4.3: whether to move the gun-drill depth, the wall ratio or `min_wall`.
- `material_floor` 0.6 and the default `min_grip` of 3 mm are our own choices.
