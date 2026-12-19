---
issue: 226
summary: "mold design research: the tool creates the mold (halves, cores, feed system, vents, pins, block) as a SolidCraft command script for the chosen process, material and machine, with part checks first; rule list with book pages and web sources (Xometry first, then Protolabs, Fictiv, Hubs), process table (injection, epoxy tooling, permanent mold, sand, plaster, Zamak by gravity, pewter and resin into silicone), machine table (Morgan-Press, PIM-Shooter, Precious Plastic, Gingery and others), material tables, SolidCraft commands per mold piece and six missing SolidCraft features, eight sub-issues"
---

## CamCraftLabs#226 - mold design: research (rules, processes, machines, materials, tool shape, SolidCraft pieces)

**Status.** Research step of CamCraftLabs#226. No code. This file is the research decision that the issue asks for before any code; the split into sub-issues is at the end. The owner's comments on CamCraftLabs#226 of 2026-12-10 widen the scope (metal casting molds, Zamak by gravity, epoxy and resin molds; a process table) and set the main goal (the tool **creates** the mold; the checks are its first step), and say that Xometry's guides are the first web source. The comments: scope (https://github.com/mkinney/CamCraftLabs/issues/226#issuecomment-7584091973), main goal (https://github.com/mkinney/CamCraftLabs/issues/226#issuecomment-7584145841), Xometry first (https://github.com/mkinney/CamCraftLabs/issues/226#issuecomment-7584349150). Points that need the owner are listed in section 10.

**Clean room.** Only numbers and behaviour are taken from the sources; every text here is in our own words. No mold design software was run and none of its output or files was read. Service-guide numbers are facts noted for comparison; where a book or a data sheet gives the same rule, the book is named next to it. Books are cited by title, edition and the page printed on the page; web pages by title, publisher, URL and the date read (all 2026-12-10).

**How the pages were read.** Book and data-sheet pages were found with the library search (`kb`, keyword mode) and then read as page images from the library PDF, because the text extractor was not allowed in this session. The page given is the number printed on the page. Where a PDF prints no page number, the entry says "PDF p. N". Where the edition or year could not be confirmed from the title page, the entry says so (section 9).

### 1. What was decided

**Decided.**

1. The tool is a **SolidCraft plugin with a CLI and MCP front end**, in a new crate `mold` in this workspace, built like `machinability`: it reads the part (STEP, or a SolidCraft design through `solidcraft-cli`), runs the moldability checks, and writes the mold as a **SolidCraft command script** (JSON, the same form as `tools/solidcraft-parts/*.json`) that `solidcraft-cli run` turns into bodies, a design and STEP. The script is the output; the tool does not link SolidCraft.
2. Two inputs set every number: the **process** (section 3) and the **material** (section 5); the machine (section 4) or flask/box sets the size limits. Each is a data file like `data/machinability/materials.json`: `data/mold/processes.json`, `data/mold/materials.json`, `data/mold/machines.json`, and the rule table `data/mold/rules.json` in the same form as `data/machinability/rules.json` (severity, title, why, source, `source_checked`, `pages`, suggestions with trade-offs).
3. The checks (section 2) come first. If the part cannot be molded as it is, the tool reports findings in the shared form (CamCraftLabs#34) with the change to make, and can offer to add draft (a `solid.draft` step in the script) before it makes the mold.
4. The mold is built from SolidCraft commands that exist today (section 6). Where a feature is missing, the tool falls back to a simpler shape and says so; the missing features are listed for SolidCraft (section 6.3), not built here.
5. The first process is **injection on a small upright machine (Morgan-Press G-100T class) in PP**, with a flat parting plane: the most sources agree there, and the owner's issue names it first. Gravity casting, Zamak, resin and epoxy follow as process rows of the same tool (section 8).

**Why.** The machinability crate already has the pieces that a mold check needs (section 7): the STEP reader, face sampling and ray casting (`access.rs` finds faces that a direction cannot reach, which is the undercut check for a pull direction), wall thickness by ray casting (`walls.rs`), the rule table and the findings builder (`rules.rs`), the page and the MCP server. SolidCraft has, today, the commands for a two-plate mold with a flat parting plane: non-uniform scale about a point, bounding solid with a margin, boolean cut keeping the tool, split by a plane, draft by a neutral plane, tapered extrude, sweep and pipe along a path, holes and patterns (section 6). Writing a command script keeps the tool outside SolidCraft, as `machinability` keeps SolidCraft outside it.

**Dropped.** (a) A tool that only checks the part: the owner's comment of 2026-12-10 asks for the mold itself. (b) Building the mold geometry in our own kernel: SolidCraft already does it, and a second kernel would be a second source of truth. (c) A CamCraft feature: the issue says probably not CamCraft; CamCraft can machine the mold halves that this tool writes as STEP. (d) Flow simulation (fill, pack, cooling): no source here gives a method that a small tool can trust; the tool uses the rules of thumb of section 2 (flow length to wall, gate and runner sizes) and says that they are rules of thumb. (e) Hot runners, multi-cavity balancing, cooling-line design and ejector-plate stacks of production molds: small upright machines use hand-separated two-plate molds (section 4).

**Cost to change.** The rules, processes, materials and machines are data; a new process or material is a new row with its sources. Moving from command scripts to a SolidCraft plugin API would change only the writer at the end.

### 2. Rule list

Each rule gets an id for `data/mold/rules.json`. "Book" sources are in section 9 with their editions. "Services" are the web guides of section 2.4; they are listed where they give a number, and where they disagree with each other or with the book. The process column says where the rule applies: I = injection, G = gravity metal casting (permanent mold, sand, plaster), Z = Zamak or pewter by gravity, R = resin casting into silicone or epoxy, E = epoxy tooling.

#### 2.1 Part checks (the first step)

| Rule id | Rule | Numbers | Why | Sources | Process |
|---|---|---|---|---|---|
| MOLD-DRAFT | every face along the pull needs draft; inside (core) faces more than outside (cavity) faces | outside faces at least 0.25-0.5 deg; inside faces 0.5-1 deg; reinforced resins 1-1.5 deg under 1 in deep, 1.5-3 deg deeper | the part shrinks onto the core and away from the cavity wall; without draft it scrapes or sticks | Campo p. 213; services: Xometry 0.5 deg minimum, by depth 0.25-0.5 (to 25 mm), 1-2 (25-75 mm), 2-3 (75-150 mm), 3-5 deg (over 150 mm); Protolabs 0.5 deg minimum, 2 deg for most; Fictiv 0.5 deg minimum, 1-2 deg smooth; Hubs 2 deg minimum plus 1 deg per 25 mm (the highest) | I, R, E |
| MOLD-DRAFT-TEXTURE | a textured face needs more draft, by its texture depth | about 1-1.5 deg per side for each 0.025 mm (0.001 in) of texture depth; keep texture off cores | the texture grips the steel as the part shrinks | Malloy p. 97; Bryce vol. II p. 267 (1 deg per 0.001 in); services agree (Xometry, Fictiv 1.5 deg per 0.001 in; Protolabs PM-T1 3 deg, PM-T2 5 deg; Hubs up to 12 deg for leather textures) | I |
| MOLD-DRAFT-SHUTOFF | a face where core and cavity steel meet (a shut-off) needs more draft | at least 3 deg | sliding steel on steel wears and flashes | services: Protolabs and Xometry 3 deg (Xometry 3-5); no book page found | I |
| MOLD-UNDERCUT | a face that the pull direction cannot reach, from either half | none fires, or a strippable undercut within the material's limit (MOLD-STRIP), or a side action, core or loose piece | the mold cannot open | own geometry check (the same ray casting as MACH-UNDERCUT); Bryce vol. III p. 58 (side actions as extra parting lines) | I, G, Z, E; R only for a hard mold |
| MOLD-STRIP | a small undercut may be pushed off if the material stretches enough | per cent undercut = (A - B) / B x 100; allowed PS under 0.5 %, ABS under 1.5 %, PP under 2 %, HDPE under 3 %, LDPE under 5 %; rounded lead-in | past its elastic strain the part stays deformed | Menges 3rd ed. p. 447 (Table 12.2); Rosato p. 594 (the formula); service: Hubs 5 % of the diameter for PP, HDPE, PA (higher than the book for PP) | I |
| MOLD-WALL | wall in the material's range | per material, section 5; typical 1-3 mm (Xometry); Protolabs 1.5-2.5 mm steady | too thin does not fill; too thick sinks, voids and runs long | Bryce vol. II p. 257 (ranges per material); services: Protolabs and Fictiv tables (section 5) | I, G, Z, R |
| MOLD-WALL-UNIFORM | thickness changes taper | taper over about 3 x the change in thickness | steps concentrate shrink stress and disturb the flow | Malloy p. 66; Bryce vol. II p. 257; services agree (Xometry, Hubs 3 x; Protolabs neighbouring walls 40-60 % of each other) | I, G, Z |
| MOLD-THICK | a section thicker than the wall around it is cored out or made of ribs | melt to solid volume change near 25 %, packing makes up about 15 % | a thick spot keeps shrinking after the gate freezes: sink or void | Rosato p. 727; Malloy p. 66 | I, G, Z |
| MOLD-CORNER | inside corners rounded; outside radius = inside radius + wall | inside about 0.5 x wall (stress factor about 1.5 at R/T 0.5), at least 0.8 mm (0.031 in) | sharp inside corners start cracks and block the flow | Campo p. 222; Rosato p. 727 (inside half the wall; outside inside plus wall); services: Fictiv and Hubs the same | I, G, Z, R |
| MOLD-RIB | rib thinner than the wall it stands on, not too tall, spaced, drafted | thickness 0.4-0.8 x wall (Malloy), at most 0.6 x wall (Bryce), 0.4-0.5 on show faces (Campo); height at most 5 x wall, usually 2.5-3; spacing at least 2-3 x wall; root radius 0.25-0.4 x wall; draft 0.5-1.5 deg | a thick rib sinks the face behind it | Malloy p. 227; Bryce vol. I p. 246; Campo p. 213; services: Xometry at most 60 %, Fictiv 50-60 %, Hubs 50 % (the thinnest); rib height Fictiv at most 2.5 x rib thickness, Xometry and Hubs 3 x | I |
| MOLD-BOSS | boss free-standing or tied by ribs; wall not over 60 % of the nominal wall | hole = screw pitch diameter; outside = 2.5 x screw major diameter; usually 3-4 gussets | a merged or thick boss sinks and voids | Campo p. 430; Malloy pp. 390-391; services: Protolabs and Xometry 40-60 % of wall, Fictiv outside 2-2.4 x the hole, Hubs outside 2 x the screw | I |
| MOLD-CORE-PIN | long thin cores bend | blind hole at most 3 x diameter (2 x for small holes); a through core about twice that, supported at both ends | the melt pressure bends a pin held at one end | Rosato p. 750; Malloy p. 393 | I, G, Z |
| MOLD-TEXT | raised or sunk text and small details | stroke at least 0.5 mm (Protolabs 0.020 in; Hubs raised 0.5 mm, 20 pt) | a narrow groove in the steel is hard to cut and to fill | services only; no book number found (finding for section 10) | I, R |
| MOLD-SHOT | part plus feed system against the machine's shot or the crucible | use 20-80 % of the shot capacity, about 50 % ideal (injection); melt = casting + feed + risers (gravity, section 2.3) | short shots below, poor melt control above | Bryce vol. I p. 61 | I, Z, G |
| MOLD-CLAMP | projected area of cavity and runners x cavity pressure under the clamp force | clamp at least 10 % above the opening force; pressure per material (section 5, t/in2) | the mold opens and flashes | Jones p. 19; Pruner and Nesch p. 15; Rees and Catoen pp. 217, 219 | I, E |
| MOLD-FLOW | flow length to wall thickness ratio under the material's limit | per material at 1 mm wall (section 5): PP 200-300, HDPE 250, LDPE 275, PS 200-250, ABS 30-150; thin wall means over 150:1 (Xometry) | a long thin path freezes before it fills | Rees and Catoen pp. 217, 219; Pruner and Nesch p. 15 | I |
| MOLD-SIZE | mold block fits the machine or the flask | the machine table (section 4) | it must fit between the platens or posts | maker manuals, section 4 | I, E, G, Z |

#### 2.2 Mold pieces (injection)

| Rule id | Rule | Numbers | Why | Sources |
|---|---|---|---|---|
| MOLD-SHRINK | cavity = part x (1 + s), s from the material | e.g. a 6 in part at 0.010 in/in makes a 6.060 in cavity; s per material in section 5; for an epoxy tool add the epoxy's own cure shrink (section 5.3) | the plastic shrinks as it cools | Bryce vol. II p. 27 |
| MOLD-PARTING | flat parting plane where it can be; the part should stay on the moving (ejector) half | male steel on the moving half, female on the fixed half | the part shrinks onto the core, which is where the ejectors are | Bryce vol. III p. 58 |
| MOLD-SPRUE | sprue fits the nozzle and tapers open toward the part | entry at least the nozzle orifice + 1.5 mm (Menges) or + 0.8 mm (0.031 in, Campo); foot at least the thickest wall + 1 mm; taper 1-4 deg (US bushings 0.5 in/ft, about 2.4 deg); seat radius 1 mm larger than the nozzle radius | the sprue must pull out; an undersized seat leaks and makes an undercut | Menges pp. 149, 206; Campo p. 640; machine seat sizes in section 4 (Morgan 1/2 in ball nose, 1 in ball seat; Gingery 45 deg cone) |
| MOLD-RUNNER | runner size by material and length; 20 % larger for each right-angle turn | diameter for 3 / 6 / 10 in runs: PE and PP 1.6 / 2.4 / 3.2 mm (.062/.093/.125 in), PS 2.4 / 2.8 / 3.2 mm, ABS 2.4 / 2.8 / 4.0 mm | pressure loss | Bryce vol. III p. 97 |
| MOLD-COLD-SLUG | cold-slug well at the runner end and each branch | about one runner diameter long, an ejector under it where possible | catches the cold front of the melt | Jones p. 349 |
| MOLD-GATE | gate into the thickest section; gate depth a fraction of the wall | depth 40-90 % of the wall: thin end for easy-flowing resins, thick end for stiff ones | the gate freezes last and sets packing | Bryce vol. III pp. 28, 107; Menges p. 206; services list gate types but give no sizes |
| MOLD-VENT | vents at the last place to fill and at runner ends | depth per material (section 5): PP, PE, PS 0.025 mm (0.001 in) at the cavity, 0.05 mm at runners; ABS 0.05 / 0.1 mm; land 0.8-3.2 mm; width 2.4-4.7 mm; relief behind the land about 0.56 mm deep | trapped air burns the plastic and stops the fill | Bryce vol. III p. 117; Campo pp. 676-678 |
| MOLD-EJECT | ejector pins as large as possible, near corners, under bosses, at rib crossings, on the moving half | one 8 mm pin better than four 4 mm pins | spreads the force, avoids marks and sticking | Bryce vol. III pp. 30, 83; Dangel 2nd ed. p. 167 |
| MOLD-ALIGN | halves aligned by pins and bushings; interlocks for long cores | four leader pin sets | registration of the halves | Menges p. 476; small machines use 2 dowels (Tormach 0.250 in, Mini-Jector two diagonal dowels; section 4) |
| MOLD-BLOCK | steel around the cavity | side walls and floor at least 1.5 x part depth; Morgan guide about 1 in of metal around the cavity; cooling channel 1 diameter from the cavity in tool steel, 1.5 in beryllium copper; channels 3-4 diameters apart | a thin plate bends and flashes | Bryce vol. III pp. 51, 54; Campo p. 620; Morgan mHUB guide PDF p. 3 |

#### 2.3 Casting, resin and epoxy rules

The ASM Handbook vol. 15 copy in the library is a reflowed electronic copy with no printed page numbers, so it is cited by PDF page.

| Rule id | Rule | Numbers | Why | Sources |
|---|---|---|---|---|
| CAST-DRAFT | draft on permanent-mold faces by depth of draw; inside (core) faces more than outside | 5 deg desirable, 2 deg outside and 3 deg inside workable; aluminium by depth: to 3 mm 10 deg, 3-13 mm 7, 13-25 mm 5, 25-127 mm 3, 127-305 mm 2 deg; aluminium at least 1 deg; less draft means fewer pours between mold repairs | the casting shrinks onto cores; sticking wears the mold | ASM Handbook vol. 15 PDF pp. 600, 606-607; Batesville design guide p. 4 |
| CAST-CORED-HOLE | cored hole draft by size; no cored hole under 6.4 mm | 6.4 x 6.4 mm deep 10 deg per side; 25 x 12.7 mm 5 deg; 51 x 25 and 102 x 51 mm 3 deg | the core must pull out | ASM Handbook vol. 15 PDF pp. 595, 607; Batesville p. 5 |
| CAST-DRAFT-SAND | sand pattern draft | about 1/8 in per foot (about 0.6 deg) on straight faces, more inside | the pattern must draw from the sand | US Navy Foundry Manual (1958) PDF p. 28 |
| CAST-SHRINK | pattern and mold scaled by the metal's shrinkage | section 5.2; the books call these guides, the real value depends on the shape and how rigid the mold is | solid contraction | ASM Handbook vol. 15 PDF p. 422; Hobbyist's Guide p. 127; Nyrstar Zamak data sheet PDF p. 1 |
| CAST-WALL | minimum wall by metal and mold | aluminium: permanent mold 4.6 mm (0.180 in, Batesville) or 2.4 mm (0.093 in, ASM); sand 3.2 mm; plaster 2.0 mm; no table of wall against flow length was found | a thin section freezes before it fills | Batesville p. 2; ASM Casting Design and Performance p. 121 (Table 1); ASM Handbook vol. 15 PDF p. 523 |
| CAST-FILLET | fillets in the mold | at least 0.8 mm (0.030 in); small fillets start mold cracks | stress and mold life | Batesville p. 3; ASM Handbook vol. 15 PDF p. 600 |
| CAST-SPRUE | tapered sprue, narrow at the bottom, sized by a choke area | taper at least 0.008 cm per cm; 13-19 mm sprues for small castings; choke area A = W / (d t c sqrt(2 g H)), c = 0.88 for a round tapered sprue | stops air being drawn in and sets the fill time | Schwam et al. (DOE 2004) p. 5; Chastain pp. 80, 88-89 |
| CAST-WELL | sprue well under the sprue | area 5 x the choke, depth 2 x the runner | takes the energy of the falling metal | Chastain p. 81; Schwam et al. p. 6 |
| CAST-BASIN | pouring basin over a certain melt size | above about 1.5 litre (90 in3) of metal; flat bottom, at least 64 mm deep | stops a vortex and air entry | Chastain p. 79 |
| CAST-GATING | sprue : runner : gate area ratio, unpressurized for aluminium | 1:2:2, 1:2:4 or 1:4:4 (unpressurized), 4:8:3 (pressurized); aluminium permanent mold 1:2:5 with the runner at least 2 x the choke; Campbell 1:1.2:1.4 natural, 1:1:4 with a foam filter | slower metal folds in less oxide | ASM Casting Design and Performance p. 76; Schwam et al. p. 13; Campbell, Castings Practice p. 24; Chastain p. 78 |
| CAST-RUNNER-END | a short extension past the last ingate | a small square end on the runner | traps the first, dirty metal | Schwam et al. p. 76; Chastain p. 82 |
| CAST-RISER | feeder on each thick section that the gate does not feed, freezing last | feeder modulus at least 1.2 x the casting modulus (2 x on a T-junction, 1.33 x on an L-junction); top slightly above the casting; feeding distance in aluminium about 2 x the section | a section that freezes last without a feeder shrinks inside | Campbell, Complete Casting Handbook pp. 663-664; Campbell, Castings Practice pp. 132-133; Chastain p. 105 |
| CAST-VENT | vents at the parting and at high points | no vent size found; permanent molds vent through the parting and a rough coating; pewter and plaster molds get fine scratched vent lines | trapped air gives misruns | ASM Handbook vol. 15 PDF pp. 594, 602; McCreight p. 95 |
| CAST-COAT | mold coating (permanent mold) | cavity 0.076-0.15 mm, at most 0.8 mm; thicker on sprue, runners and risers; sprayed on a mold at about 205 C; fully dry before the pour | insulates, stops soldering, lets air out; a wet coat explodes | ASM Handbook vol. 15 PDF pp. 601-604, 608; Schwam et al. pp. vi, 77 |
| CAST-MACHINING | machining allowance on cast faces that will be machined | 0.8-1.6 mm up to 250 mm, up to 3.2 mm larger; Batesville by size 1.1 mm (to 152 mm) to 2.3 mm (to 610 mm) | scale and distortion | ASM Handbook vol. 15 PDF p. 607; Batesville p. 9 |
| CAST-MELT | the crucible must hold casting + sprue + runners + risers (the shot limit for a kiln or small furnace) | a No. 20 crucible holds about 27 kg (60 lb) bronze or 9 kg (20 lb) aluminium; about 45 kg (100 lb) of bronze is the most two people should lift; the sum itself is our arithmetic | the mold must fill in one pour | Ammen p. 173; Guy Thomas p. 100 |
| CAST-DRY | mold, tools and coating dry and preheated before the pour | preheat permanent molds to working temperature; a damp mold or tool makes molten metal spit or explode | safety | Hobbyist's Guide p. 11; Guy Thomas p. 100; ASM Handbook vol. 15 PDF pp. 602, 604 |
| RESIN-BOX | silicone at least 12.7 mm (1/2 in) around and above the model; keys, pour spout at the low point of the fill, vents at the high points | 12.7 mm; brush-on molds at least 9.5 mm | a stiff mold that keeps its shape | Smooth-On silicone data sheets PDF p. 2; Smooth-On tutorials (web) |
| RESIN-DEGAS | silicone degassed, resin degassed or pressure-cured | 29 inHg until it rises, breaks and falls, plus 1 min; urethane at 60 psi through the cure | bubbles | Mold Max and Smooth-Sil data sheets PDF p. 2; Smooth-Cast 300 data sheet PDF p. 2 |
| RESIN-INHIBIT | platinum silicone is not cast against latex, tin silicone, sulfur clay or fresh urethane and epoxy; cure above 18 C | 65 F minimum; urethane below 50 % humidity | cure failure | Mold Star and Smooth-Sil data sheets PDF p. 1; Smooth-Cast 300 PDF p. 1 |
| EPOXY-LIMITS | epoxy tool below its service temperature, framed in metal, with generous draft and shallow vents | service temperature in section 5.3 against the melt temperature of section 5.1; draft 3-5 deg and vents 0.05 mm for soft inserts (Formlabs, printed resin) | the epoxy softens and the cavity deforms | Sika data sheets pp. 1-3; Formlabs (web) |

#### 2.4 Web services: Xometry first, then the others

Xometry was read first, as the owner asked on CamCraftLabs#226. Its main design-guide page loaded only its table of contents, so the numbers come from its other pages, listed here. Each tip in our own words, with its numbers:

| Xometry tip | Numbers | Page |
|---|---|---|
| draft every face; more on textured faces | at least 0.5 deg; up to 5 deg on medium texture | Custom Plastic Injection Molding Services |
| texture depth sets the draft | MT11010 0.025 mm about 1.5 deg; MT11020 0.038 mm about 2.5 deg; MT11030 0.051 mm about 3 deg | same |
| ribs thinner than the wall, drafted | 40-60 % of the outer wall | same |
| core out bosses, groove their base, tie them to walls | 30 % of the wall (depth of the groove; the page is not clear whether it means the boss depth) | same |
| tool tolerance | mold machining +/-0.13 mm (0.005 in) plus 0.002 in/in for shrink; repeatability +/-0.1 mm (0.004 in) or better; critical features cut steel-safe | same; Manufacturing Standards |
| draft from geometry, more for texture and depth | 0.5-5 deg typical; 1-1.5 deg per 0.025 mm of texture; walls over 50 mm deep 2-3 deg | Draft Angle: Calculations and Best Practices |
| draft by wall depth | up to 25 mm: 0.25-0.5 deg; 25-75: 1-2; 75-150: 2-3; over 150: 3-5; heavy texture 5-7 deg | same |
| draft by friction of the material | soft plastics 3-5 deg; acetal, PTFE 0.25-1 deg; elastomers 5-7 deg | same |
| shrink by family | amorphous (ABS) 0.4-0.8 %; semi-crystalline (PP) 1.0-2.5 % | same |
| rib proportions | thickness at most 60 % of the wall (40 % on gloss faces); height at most 3 x rib thickness; base radius 0.5-1 x wall; draft 0.5-1.5 deg; spacing at least 2.5-3 x wall; taper thickness changes over 3 x the change | Plastic Ribs for Injection-Molding Design |
| sink control | ribs and bosses 40-60 % of the wall; groove 30 % of the wall deep at 30 deg; light textures hide sink | Managing Sink in Injection Molding Designs |
| tolerance-friendly design | even walls, coring, ribs instead of thick walls, more gates on complex parts; draft 0.5-3 deg | Introduction to Injection Molding Tolerances |
| gate types | edge (fan, tab), tunnel, cashew, direct sprue, diaphragm, hot runner; no sizes | Types of Injection Molded Gates |
| side actions | slides (outside undercuts), lifters (inside), hand-loaded cores (low volume), unscrewing and collapsible cores; no numbers | Types of Injection Molding Side Actions |
| webinar rules | at least 1 deg per wall; shut-offs 3-5 deg; about +1 deg for texture; very short walls at least 0.25 deg | On-Demand Webinar: The Path to Production |
| wall | 1-3 mm typical | Rapid Injection Molding |
| thin wall | under about 1 mm, or flow length to thickness over 150:1 | Thin-Wall Injection Molding |
| general tolerance | about +/-0.13 mm typical, +/-0.025 mm precision | Comprehensive Guide to Plastic Injection Molding |
| HDPE shrink | 1.5-4.0 % | HDPE Injection Molding Services |

Xometry's quote comes with design-for-manufacturing feedback and a report to approve before the tool is cut (webinar: the review takes the first two days). No feedback page with numbers beyond the tips above was found.

**Where the others differ from Xometry.** Protolabs, Fictiv and Hubs (Protolabs Network; one company with Protolabs, so counted once when sources are counted) agree with Xometry on most rules. The differences:

- **Minimum draft:** Hubs asks for 2 deg plus 1 deg per 25 mm of height on one page, and 0.5 deg absolute minimum on another; Xometry, Protolabs and Fictiv say 0.5 deg minimum.
- **Rib thickness:** Hubs 50 %, Fictiv 50-60 %, Xometry and Protolabs up to 60 %. **Rib root radius:** Xometry 0.5-1 x the wall, Fictiv 0.25-0.5 x the rib, Hubs over 0.25 x the rib (Xometry's is much larger; the books side with Fictiv and Hubs: Malloy 0.25-0.4 x wall).
- **Tool tolerance:** Protolabs +/-0.003 in machining plus 0.002 in/in; Xometry +/-0.005 in plus 0.002 in/in; Hubs +/-0.25 mm part tolerance standard.
- **Undercuts:** Hubs allows stripping up to 5 % of the diameter for PP, HDPE, PA; the book (Menges) gives PP under 2 %, HDPE under 3 %. The tool takes the book.
- **Wall per material:** Protolabs and Fictiv tables differ on PS (0.035-0.150 in against 0.025-0.125 in) and PP (0.035 against 0.040 in minimum).
- **Text:** Protolabs stroke 0.020 in (0.5 mm); Hubs raised 0.5 mm, 20 pt; Xometry and Fictiv give none.
- **Gates:** every service lists gate types; none gives a gate size. The sizes come from the books (MOLD-GATE).

**Web pages read (all 2026-12-10).**

- Xometry: Custom Plastic Injection Molding Services, https://www.xometry.com/capabilities/injection-molding-service/; Manufacturing Standards, https://www.xometry.com/manufacturing-standards/; Draft Angle: Calculations and Best Practices, https://www.xometry.com/resources/injection-molding/draft-angle/; Plastic Ribs for Injection-Molding Design, https://www.xometry.com/resources/injection-molding/plastic-ribs-for-injection-molding-design/; Managing Sink in Injection Molding Designs, https://www.xometry.com/resources/injection-molding/managing-sink-in-injection-molding-designs/; Introduction to Injection Molding Tolerances, https://www.xometry.com/resources/injection-molding/introduction-to-injection-molding-tolerances/; Types of Injection Molded Gates, https://www.xometry.com/resources/injection-molding/injection-molding-gate-types/; Types of Injection Molding Side Actions, https://www.xometry.com/resources/injection-molding/injection-molding-types-of-side-actions/; On-Demand Webinar: The Path to Production, https://www.xometry.com/resources/injection-molding/on-demand-webinar-the-path-to-production-injection-molding/; Rapid Injection Molding, https://www.xometry.com/resources/injection-molding/rapid-injection-molding/; Thin-Wall Injection Molding, https://www.xometry.com/resources/injection-molding/thin-wall-injection-molding/; Comprehensive Guide to Plastic Injection Molding, https://www.xometry.com/ultimate-guide/injection-molding/; HDPE Injection Molding Services, https://www.xometry.com/capabilities/injection-molding-service/hdpe-injection-molding/
- Protolabs: Plastic Injection Molding Design Guidelines, https://www.protolabs.com/services/injection-molding/plastic-injection-molding/design-guidelines/; Design Stronger Molded Parts with Ribs, Gussets, and Durable Materials, https://www.protolabs.com/resources/design-tips/design-stronger-molded-parts/; Plastic Boss Design on Molded Parts, https://www.protolabs.com/resources/design-tips/plastic-boss-design-on-molded-parts/; The Definitive Guide to Injection Molding (Protolabs, 2022, library PDF), pp. 9-11
- Fictiv: Injection Molding Design Guide (Fictiv, 2021, library PDF), pp. 8, 10, 12, 14-15, 17-19, 21, 25-26
- Hubs (Protolabs Network): Injection molding design guide, https://www.hubs.com/guides/injection-molding/; Why is draft angle design essential for injection molding?, https://www.hubs.com/knowledge-base/draft-angle/

### 3. Process table

The process is an input of the tool, like the material. One row per process; the numbers are the limits that the tool uses, with their sources.

| Process | Mold | Limits the tool uses | Feed system | Sources |
|---|---|---|---|---|
| Injection on a small upright machine (PP, PE, PS, ABS) | aluminium or steel halves, hand separated | shot and clamp of the machine (section 4); material temperatures, shrink, walls, vents (section 5.1); draft and part rules (section 2.1) | sprue fitted to the machine's nozzle, runner, gate, vents, cold-slug well; ejector holes where the machine has knock-outs | section 2.2; machine manuals |
| Epoxy tooling for injection | cast aluminium-filled epoxy cavity in a metal frame | epoxy service temperature (57-220 C by product, section 5.3) above the mold temperature, and the melt not much above it; combined shrink (plastic + epoxy cure); no pressure limit or shot life in any data sheet; makers: up to 1,000 parts (Mini-Jector), about 100 for printed molds (HoliPress) | as injection, with 3-5 deg draft and shallow vents | Sika EC-415, EC-433, EC-439 pp. 1-3; EpoxAcast 655 PDF p. 1; X p. 38; H p. 7; Formlabs (web) |
| Gravity, permanent metal mold (aluminium, copper alloys) | gray iron or steel, H11/H14 inserts, coated | aluminium poured at 675-790 C (845 C for thin walls), held within +/-8 C; copper alloys 980-1230 C; mold preheated to working temperature (DOE trials 315 C); life 100 to over 250,000 pours, inserts 5,000-20,000; wall 4.6 mm (Batesville) or 2.4 mm (ASM); tolerance 0.38 mm for the first 25 mm plus 0.003 mm/mm; draft by depth (CAST-DRAFT) | basin, tapered sprue with choke, well, runner 1:2:5, ingates, risers, vents at the parting | ASM Handbook vol. 15 PDF pp. 598-600, 605-606; Batesville pp. 2, 4, 7, 9; Schwam et al. pp. 13, 35 |
| Gravity, sand (reference) | green or bonded sand in a flask, wood or printed pattern | wall 3.2 mm (aluminium); draft about 1/8 in per foot; tolerance from 0.76 mm | basin, sprue, runner, gates, risers; gating 1:2:2 to 1:4:4 | ASM Casting Design and Performance pp. 76, 121; Batesville pp. 7, 9; US Navy Foundry Manual PDF p. 28; Chastain pp. 78-89, 105 |
| Gravity, plaster (reference) | plaster or gypsum cement, dried | non-ferrous only (the plaster breaks down at 1195 C); not for magnesium or copper with over about 5 % lead; dried at 120-260 C to at least 13 mm deep; walls 0.64-1.02 mm possible; freezes over 4 x slower than green sand | as sand, with vents scratched in | ASM Handbook vol. 15 PDF pp. 523-527 |
| Zamak and ZA by gravity from a kiln or small furnace, into a steel or iron mold | gray iron or 1020 steel (H11 for a polished face); graphite also used | melting range Zamak 3 381-387 C, Zamak 5 380-386 C, ZA-8 375-404 C, ZA-12 377-432 C; shrink Zamak 0.4-0.5 %, ZA-8 0.8 %, ZA-12 0.75 %; ZA-8 is the preferred permanent-mold zinc alloy; ZA-12 needs gates and risers like aluminium; **no pour temperature for Zamak 3 or 5 by gravity and no mold preheat were found** (section 10); crucible volume is the shot limit (CAST-MELT) | as permanent mold | Nyrstar Zamak data sheet PDF p. 1; Nathan Trotter ZA-12 data sheet PDF p. 1; ASM Handbook vol. 15 PDF pp. 596-597, 1737, 1753; RotoMetals (web) |
| Pewter by gravity into high-temperature silicone (Zamak refused) | tin silicone rated for heat (Mold Max 60), post-cured and dusted | Mold Max 60 is rated to 294 C (560 F). **The check compares the pour temperature, not the melting range, with the silicone's rating, and passes only a pour below the rating.** No source gives a margin, so the tool adds none and says that the margin is not known (section 10). The only pour figure is about 290 C from a hot plate, for *low-melting* pewter (Smooth-On tutorial): that alloy passes, 4 C under the rating. Pewter alloys melt at 237-293 C (458-560 F, McCreight p. 89); an alloy whose melting range reaches the rating cannot be poured below it and is refused, and an alloy with no pour temperature from a source is refused until one is found; **Zamak 3 melts at 387 C (728 F), above that rating**, so Zamak into silicone needs a silicone rated higher, and none with a number was found; silicone shrink 0.0015; post-cure 4-5 h at 65 C to drive out moisture; life in pours not found | pour spout and fine vents cut in the silicone; keys | Smooth-On Mold Max 60 and pewter tutorial (web); McCreight pp. 89, 100-101; RotoMetals Zamak 3 (web); Tekcast HT-7M (web, no number) |
| Resin casting into silicone (urethane, epoxy) | platinum or tin silicone in a box | silicone at least 12.7 mm around the model; silicone max 205-232 C (far above any resin exotherm here); silicone shrink under 0.001; resin shrink 0.0065-0.01 (Smooth-Cast 300); degas at 29 inHg or pressure-cure at 60 psi; release agent for resin into platinum silicone; draft optional (the mold flexes) | pour spout at the low point of the fill, vents at high points, keys on the parting face | Smooth-On data sheets PDF pp. 1-2; Smooth-On tutorials (web) |
| Resin casting into an epoxy mold | rigid epoxy, released | as resin into silicone, but rigid: undercut and draft rules of injection apply (no flex) | as above | EpoxAcast 655 PDF pp. 1-2 |
| Rotational molding of plastic powder (hollow parts; added by CamCraftLabs#618) | closed hollow mold charged with powder | corner radius at least 3/16 in; corners of 45 and 75 deg rarely fill; wall not under about 0.05-0.06 in; rib or passage at least 4 x the wall; no solid bosses; 6-8 deg taper on deep ribs, joined double walls and handles; shrinkage 1.25-2.5 % (crosslinked PE) | none: no gate, runner, shot or clamp | AMCP 706-312 (1975) pp. 1-3, 2-7, 5-7, 6-1, 6-3, 6-4 |
| Molded rubber (seals, grommets, lip seals; added by CamCraftLabs#619) | one generic elastomer, hardness in Shore A | corner radius seen from the top 0.25 mm possible, over 1.27 mm better; edges on the parting line square; hole depth at most 2 x the diameter, diameter at least 1.27 mm; a knife edge ends in a flat of at least 0.25 mm; hardness under 30 or over 80 Shore A is hard with deep undercuts; rubber over an insert at least 0.51 mm; the undercut has no cited limit (OPEN-RUBBER-UNDERCUT) | none: no rib, boss or gate rule is cited for rubber | Minnesota Rubber and Plastics design guide (2011) pp. 2-4, 2-5, 2-6 |

### 4. Machine table (small injection machines)

Values as the source gives them (inch where the maker works in inch). Letters point to the sources under the table. A blank means not found; nothing is filled in from memory.

| Machine | Shot | Clamp | Mold size (W x L x height) | Nozzle and sprue seat | Heat | Injection | Sources |
|---|---|---|---|---|---|---|---|
| Morgan-Press G-100T | 6 in3 (4 oz) | 20 t, air toggle; at most 10 t against the nozzle alone | 8 x 11 in plan, 7.5 in stack (mHUB also gives under 6 x 9 in and 18 in2 parting area); semi-automatic molds 5-7.5 in high | ball nose 1/2 in spherical radius; orifices 1/8, 3/16 (standard), 1/4 in; seat cut with a 1 in ball end mill 3/32-1/8 in deep; sprue 7/32 in at the nozzle end with the 3/16 orifice | 0-800 F (430 C), barrel and nozzle zones | air-driven ram, 12,000 psi maximum, most jobs 3,000-6,000 psi | G pp. 6, 12-13, 24, 26-31; P pp. 1, 3, 6; M PDF pp. 1-3 |
| Morgan-Press G-55T, G-125T | not found | not found | not found | nozzles ending -125 are for the G-125T | not found | air | G p. 24 |
| PIM-Shooter 150A (LNS) | 1.1 in3, 18 g PS (manual 2018); 1.0 in3, 16 g PS (web) | hand vise; C-clamps, toggle clamp or bolted halves | 8.0 W x 5.0 H x 5.0 D in | nozzle tip enters the sprue hole; sprue at least 0.25 in; nozzle to mold gap at most 1/2 in | 400 W, up to 500 F | hand lever on a ram, over 1,000 psi in the cavity | L pp. 6, 11, 13-14, 16; W4 |
| LNS 300A | 2.0 in3, 32 g PS | not stated | 8.0 x 5.0 x 5.0 in | not stated | 400 W, 500 F | air | W3 |
| Precious Plastic injection (v2) | 150 cm3 barrel | none: the mold screws onto the barrel thread | up to 360 x 330 mm | barrel end BSPT 1 in (2016 drawing); G 1/2 female (community page) | 4 band heaters, 2 PID, 0-400 C | lever plunger, 44-45 bar | PP sheet 3/10 and BOM; W1, W2 |
| Arbor injection (ZMAX v1.1) | 400 g | not stated | not stated | nozzle 6-8 mm | 6 x 300 W, 300 C | arbor-press plunger, 30 mm bore | W5 |
| Gingery DIY molder | 1/2 oz | C-clamp, then a bolted fixture | not fixed; a 3 x 4 in table lifts the mold to the nozzle | 45 deg conical nozzle into a 45 deg seat; 1/8 in sprue, 1/2 in countersink 1/8 in deep | 250 W cartridge, 300-400 F | hand lever, 1/2 in bore | Gi pp. 6, 9, 11-12, 17, 47-48, 100-101 |
| HoliPress V1.3 | 16 cm3 | machine vise | 0-190 mm under the barrel; aluminium frames for printed molds 100 x 60 x 40 or 60 x 60 x 30 mm | orifice 3 mm | 400 W, up to 300 C | hand lever, 16 mm piston | H pp. 3-5, 7, 9 |
| Galomb B-100 | 1 in3 (16 cm3), about 17 g PS | vise | 2.50 W x 2.63 H x 4.00 L in | orifice 0.125 in; sprue 1.25 in from the back plate | 400 W, 600 F | hand lever | Ga PDF p. 5 |
| Galomb S-100 (+ M-100) | 16 cm3 (kits for 10 or 23 cm3) | vise | same as B-100 | same | 600 W, 600 F | hand lever | Ga PDF p. 3 |
| Tormach injection molder (on a PCNC mill) | 1 oz | machinist's vise | set by the mill's Z travel | 90 deg countersink 0.300-0.400 in deep; sprue 0.100-0.200 in | up to 900 F | the mill's Z axis drives a sprung ram | T pp. 5, 10-11, 19, 23 |
| Mini-Jector Model 55 | up to 1 oz PS (operating section; the cover says 4 oz: read the plate) | 11.75 t hydraulic, 7.5 deg V self-clamping mold; projected area at most 6 in2 | blanks 2 5/8 x 6 and 3 x 7 in | flat nozzle face 9/16 in, flat mold top with no recess; H-13 sprue plate | 3 zones, up to 700 F | hydraulic screw | X pp. 2-3, 8, 36-39, 42 |

**Mold mounting** (what the tool must model on the mold block): Morgan manual molds sit on the table's 9/16 in centre stud with the sprue seat up; semi-automatic molds clamp through eight 3/8-16 holes on an 8 in circle, the upper half hangs on 3/8 in shoulder bolts, four 3/8-16 knock-out rods work the ejector plate (G pp. 12, 27-31). PIM-Shooter: aluminium molds, epoxy or printed molds in a frame (L p. 12). HoliPress: aluminium or steel up to about 5,000 parts, acrylic, or printed Rigid 10K up to about 100 parts (H p. 7). Mini-Jector: no ejection, two diagonal dowels, epoxy cavities up to 1,000 parts (X pp. 36-39). Gingery: steel or aluminium; aluminium sprue seats wear (Gi p. 80). Tormach: aluminium blanks on 0.250 in dowels (T p. 19).

**Where the sources disagree.** Morgan air pressure: the Protohaven procedure allows 200 psi line pressure for 20 t, Morgan's own manual limits it to 160 psi (100 psi gives 12.5 t) (P pp. 3, 6; G pp. 6, 34). The present maker lists a second model at 7.5 in3 and 9,000 psi (W6), so the barrel of a given machine must be read from it. Morgan mold envelope: 8 x 11 in against under 6 x 9 in in the same mHUB guide; the posts at 8.75 in centres (G pp. 3, 30) are the real side limit. Precious Plastic nozzle thread differs by version. No official spec was found for Precious Plastic v3/v4, Buster Beagle (its page refused the reader) or the Morgan G-55T.

**Sources.** G: Morgan Industries, Operating Instructions, Morgan-Press Models G-125T, G-100T and G-55T (07/13). P: Protohaven, Morgan-Press Injection Molder SOP, Model G-100T (no date). M: mHUB Metals Lab, Morgan Injection Molder G-100T user guide, V1.0, 2017 (no printed pages). L: LNS Technologies, PIM-Shooter Bench Plastic Injector Model 150A Operating and Safety Manual, 2018 (PIM150-MAN-1218). Gi: V. R. Gingery, The Secrets of Building a Plastic Injection Molding Machine, 1997 (4th printing 2003). H: HoliMaker catalogue, version 10/2021. Ga: Galomb Mix-Molder System / Model B-100 technical data sheet, 2020 (no printed pages). T: Tormach Injection Molder Operator Manual UM10158, 2013. X: Miniature Plastic Molding, Mini-Jector Model 55 Instruction Manual (no date). PP: Precious Plastic kit, injection barrel drawing V2.0 (2016) and injection bill of materials (2020). Web, read 2026-12-10: W1 Work with the injection machine, Precious Plastic Community, https://community.preciousplastic.com/how-to/work-with-the-injection-machine; W2 Injection, Precious Plastic Academy (One Army), https://onearmy.github.io/academy/build/injection; W3 Model 300A, LNS Technologies, https://www.techkits.com/products/model-300a; W4 Model 150A, LNS Technologies, https://www.techkits.com/products/model-150a; W5 Arbor injection machine (ZMAX), PlasticHub, https://service.polymech.info/api/vfs/get/machines/injection/elena-zmax/bazar/raw.html; W6 MADE-RITE, Morgan-Press page, https://www.made-rite.biz/.

### 5. Material tables

#### 5.1 Plastics (injection)

From Rees and Catoen (melt and mold temperature, flow ratio, tonnage, injection pressure pp. 217, 219; shrinkage pp. 216, 218) unless marked; J = Jones (Tables 3.5 p. 43, 3.6 p. 53); walls Bryce vol. II p. 257; vents Bryce vol. III p. 117 and Campo p. 678; stripping Menges p. 447; service walls Protolabs (web) and Fictiv p. 8.

| | PP | HDPE | LDPE | PS (GPPS) | ABS |
|---|---|---|---|---|---|
| Melt, C | 230-275 (J 200-280) | 200-280 (J 210-270) | 170-240 (J 180-240) | 180-280 (J 170-280) | 195-240 (J 190-290) |
| Mold, C | 15-65 (J 50-80) | 10-70 (J 20-60) | 10-50 (J 20-60) | 10-85 (J 20-80) | 38-93 (J 40-80) |
| Shrinkage, % | 1-2.5 | 1.2-2.2 (Xometry 1.5-4.0) | 1.5-3 | 0.4-0.7 | 0.5-0.8 |
| Wall, mm (book) | 0.64-7.6 | 0.51-6.4 | 0.76-6.4 | 0.76-6.4 | 0.76-3.2 |
| Wall, in (Protolabs / Fictiv) | 0.035-0.150 / 0.040-0.150 | PE 0.030-0.200 / same | PE, same | 0.035-0.150 / 0.025-0.125 | 0.045-0.140 / same |
| Flow length to wall at 1 mm | 200-300 | 250 | 275 | 200-250 | 30-150 |
| Vent depth cavity / runner, mm | 0.025 / 0.05 | 0.025 / 0.05 | 0.025 / 0.05 | 0.025 / 0.05 | 0.05 / 0.1 |
| Clamp, t/in2 | 2-3 | 2-2.5 | 1.5-2 | 2-4 | 4-6 |
| Injection pressure, MPa | 100-130 | 100-200 | 80-120 | 100-200 | 120-140 |
| Strippable undercut | under 2 % | under 3 % | under 5 % | under 0.5 % | under 1.5 % |
| Draft (Hubs, min / recommended) | 1 / 2 deg | PE 0.5 / 1.5 deg | PE 0.5 / 1.5 deg | none | none |

The clamp row is tons per square inch of projected area, as the book gives it; the tool converts it. No book here gives a cavity pressure per material, only these tonnage figures; the tool uses them for MOLD-CLAMP and says so. Small hand and air machines reach far less than the injection pressures in the table (Morgan 12,000 psi = 83 MPa; PIM-Shooter over 1,000 psi = about 7 MPa), so MOLD-FLOW is the limit that matters on them: the flow ratios of the table are for production pressures, and the tool must say that a hand machine fills less far. No source here gives a flow ratio for a hand machine (section 10).

#### 5.2 Metals (gravity casting)

| | Aluminium (A356 and similar) | Zinc (Zamak 3, 5; ZA-8, ZA-12) | Bronze | Pewter (tin alloy) |
|---|---|---|---|---|
| Pour temperature | permanent mold 675-790 C, thin walls to 845 C (ASM 15 PDF p. 605); sand 680-815 C (1250-1500 F, Ammen p. 190) | Zamak 3, 5: not found; ZA-12 under 500 C (930 F, RotoMetals) | 1065-1230 C (1950-2250 F, average 2150 F, Ammen p. 188); about 1150 C (Guy Thomas p. 100); permanent mold 980-1230 C (ASM 15 PDF p. 606) | about 290 C from a hot plate, for low-melting pewter only (Smooth-On); not found for the other alloys |
| Melting range | not found for A356 | Zamak 2 379-390 C, Zamak 3 381-387 C, Zamak 5 380-386 C, ZA-8 375-404 C (Nyrstar); ZA-12 377-432 C (Nathan Trotter) | not found | 237-293 C (458-560 F) across the alloys (McCreight p. 89) |
| Shrinkage | 1.3 % (5/32 in/ft; ASM 15 PDF p. 422, US Navy PDF p. 28); 1.2 % (Hobbyist's Guide p. 127) | 0.4-0.5 % Zamak; 0.8 % ZA-8 (Nyrstar); 0.75 % ZA-12 (Nathan Trotter) | 1/8-1/4 in/ft, 1.0-2.1 % (US Navy PDF p. 28); brass 1.4-1.5 % | not found |
| Minimum wall, gravity | permanent mold 4.6 mm (Batesville p. 2) or 2.4 mm (ASM Casting Design and Performance p. 121); sand 3.2 mm | not found for gravity | not found | not found |
| Mold preheat | permanent mold to working temperature; 315 C in the DOE trials (Schwam et al. p. 35); coating sprayed at about 205 C | not found | investment mold baked at 450 C and poured warm (Guy Thomas p. 99) | metal mold about 93 C (200 F, McCreight p. 100) |
| Density | 2.41 g/cm3 (ASM Casting Design and Performance p. 78) | Zamak 2 6.8, Zamak 3 6.6, Zamak 5 6.7, ZA-8 6.3, ZA-12 6.0 g/cm3 (Nyrstar; Nathan Trotter) | liquid 7.4 g/cm3 (0.266 lb/in3, Chastain p. 89) | not found |

#### 5.3 Mold materials: epoxy tooling and silicone

| Product | Service temperature | Compressive strength | Cure shrink (in/in) | Pot life / demold | Use | Source |
|---|---|---|---|---|---|---|
| Sika EC-415 (aluminium filled) | up to 220 C (425 F) | 110 MPa | 0.0075; 0.0037 with 50 vol % aluminium shot | 2-3 h / 24 h | injection molds, RTM | Sika EC-415 data sheet pp. 1-2 |
| Sika EC-433 (aluminium filled) | 160 C continuous, 177 C intermittent | 111-129 MPa (16,100-18,650 psi) | 0.004-0.005; 0.002-0.003 filled | 120-270 min / 24 h | prototype injection molds, RIM, vacuum forming | Sika EC-433 data sheet pp. 1-2 |
| Sika EC-439 (binder for ceramic fill) | up to 150 C (300 F) after post-cure | 110 MPa | 0.001 filled | 6-7 h | prototype injection molds; castings up to 6 in thick | Sika EC-439 data sheet pp. 1-2 |
| Smooth-On EpoxAcast 655 | HDT 57 C room cure; 108 C with HT hardener and post-cure | 86 MPa; 108 MPa with HT | 0.0006; 0.001 with HT | 30 min-4 h / 3-24 h | injection molds, vacuum forming | EpoxAcast 655 data sheet PDF p. 1 |
| Mold Star 15 / 16 / 30 (platinum silicone) | 232 C | | under 0.001 | 50 / 6 / 45 min; demold 4 h / 30 min / 6 h | resin casting molds | Mold Star 15/16/30 data sheet PDF p. 1 |
| Mold Max 10-40 (tin silicone) | 205 C | | 0.001 (Mold Max 30 0.002, 40 0.004) | 45 min / 24 h | resin casting; low-melt metal | Mold Max series data sheet PDF p. 1 |
| Smooth-Sil 935-960 (platinum) | 232 C | | under 0.001 | 25-60 min / 6-24 h | resin casting | Smooth-Sil series data sheet PDF p. 1 |
| Smooth-Cast 300 series (urethane, cast into the mold) | HDT 49 C | | 0.0065-0.01 | 30 s-20 min / 4 min-4 h | the cast part | Smooth-Cast 300 data sheet PDF p. 1 |

Epoxy cure rules from the same sheets: harden 24 h at room temperature, then at least 3 h at 65 C on the model before demolding; post-cure in steps (2 h each at 93, 121, 149 C, EC-415 also 177 C); heat and cool at most about 30 C per hour; cast copper cooling lines in; brace large tools with steel bars; bulk out with aluminium grain (EC-415 pp. 2-3; EC-433 pp. 2-3; EC-439 p. 1). **No data sheet gives an injection pressure limit or a life in shots for cast epoxy.** The only shot-life numbers found are the machine makers' (Mini-Jector epoxy cavities up to 1,000 parts, X p. 38; HoliPress printed molds up to about 100, H p. 7). Formlabs (web) gives, for printed resin inserts, draft 3-5 deg, vents 0.05 mm deep, a metal frame, and 60-180 bar in its case studies; those are for printed resin, not cast epoxy, and are used only as a lower bound (section 10).

### 6. How each mold piece is built in SolidCraft

Checked against SolidCraft 0.58.0 (`solidcraft-cli --version`), command registry `crates/engine/src/cmd/features.rs` lines 21-128 and `crates/engine/src/cmd/surface_analysis.rs` lines 28-42 of the SolidCraft source. The tool writes these commands into a script; `solidcraft-cli run` builds it.

#### 6.1 Commands the tool uses

| Command | What the tool uses it for | Key parameters |
|---|---|---|
| `solid.scale` | the part grown by the shrinkage | `bodies`, `factor` or `factors: [x, y, z]` (a different shrink across and along the flow), `origin` |
| `solid.draft` | add draft to the part faces before the mold is cut | `faces`, `angle`, `neutral` (a plane: the parting plane), `pull` |
| `solid.bounding_solid` | the mold block around the part | `bodies`, `margin` (the wall of MOLD-BLOCK) |
| `solid.box` | a block of a set size (the machine's mold size), the silicone mold box | `length`, `width`, `height`, `corner` or `center` |
| `solid.combine` | block minus part = cavity | `target`, `tools`, `operation: cut`, `keep_tools: true` |
| `solid.split_body` | the two halves at the parting plane; a side core at a second plane | `body`, `plane` or `tool: {body, point}` (one face of a body, its surface extended) |
| `solid.extrude` | sprue (a circle with `taper`, `operation: cut`), gates and vents (shallow cuts from a sketch on the parting face) | `distance`, `taper`, `operation`, `targets` |
| `solid.revolve` | sprue and nozzle seat (a profile with the ball seat radius and the taper) | `axis`, `angle` |
| `solid.sweep`, `solid.pipe` | runners: a half-round or trapezoid profile swept along a path on the parting face; a round runner as a pipe cut into both halves | `sketch`, `path_sketch`, `path`; `diameter` |
| `solid.cylinder`, `solid.hole`, `solid.pattern.*`, `solid.mirror` | dowel pins and their holes, ejector pin holes, bolt holes to the platen | `diameter`, `depth`, `type`, `targets` |
| `solid.sphere` | keys of a silicone mold (half spheres joined to one half, cut from the other) | `radius`, `center`, `operation` |
| `solid.shell` | a thin mold box or a mother mold | `faces`, `thickness`, `direction` |
| `solid.move` | lay the part in the mold axes (pull along Z) | `translate`, `axis`, `angle`, `copy` |
| `inspect.measure` | part, feed and riser volume (MOLD-SHOT, CAST-MELT), bounding box (MOLD-SIZE) | output `volume_mm3`, `bbox` |
| `inspect.draft`, `inspect.accessibility` | a picture for the user (draft and reach colours); display only | `pull`, `angle`; `direction` |
| `file.export`, `body.rename` | STEP of each mold piece, named | `format`, `bodies` |

#### 6.2 Each mold piece

| Mold piece | Built with | Missing in SolidCraft |
|---|---|---|
| Part scaled by the shrinkage | `solid.scale` with `factors` about the part's centre | nothing (a non-uniform scale exists); a shrink that differs by direction is just three factors |
| Draft on part faces | `solid.draft` with the parting plane as `neutral` and the pull direction | **draft from a parting line** (a neutral that is not a plane) and **split draft** (one face drafted both ways from a parting line that crosses it); no **per-face draft numbers** (`inspect.draft` only colours the view): the tool measures draft itself from the mesh, as `machinability` measures angles |
| Mold block | `solid.bounding_solid` with `margin`, or `solid.box` at the machine's mold size | nothing |
| Cavity | `solid.combine` cut, `keep_tools: true` | nothing |
| Halves on a flat parting plane | `solid.split_body` with `plane` | nothing |
| Halves on a stepped or curved parting surface | a surface made from the parting line (`surface.ruled`, `surface.patch`, `surface.stitch`), then `solid.split_body` with `tool` | **split by a surface body of several faces** (`tool` takes one face, extended); **parting line and parting surface generation** (find the silhouette edges for a pull direction and run them out to the block edge). Until then: flat or one-step parting planes only, and the tool says so |
| Cores, side pieces, loose pieces | split the block again with a plane (`solid.split_body`), or intersect a box with the cavity (`solid.combine intersect`), and `solid.move` it to its own body | **core/cavity and slide tools** (pull direction per piece and a check that each piece can leave); the tool checks this itself with the undercut check per piece |
| Sprue and nozzle seat | `solid.revolve` of the profile (ball seat radius, taper, entry diameter) with `operation: cut`, or `solid.extrude` of a circle with `taper` | no cone primitive (the revolve does it) |
| Runners | `solid.sweep` of a half-round or trapezoid profile along a path sketch on the parting face, `operation: cut`, into one half (half-round) or both (full round) | nothing; the path is a sketch the tool writes |
| Cold-slug well | `solid.extrude` cut of a circle at the runner end | nothing |
| Gates | a sketch on the parting face, `solid.extrude` cut to the gate depth | nothing |
| Vents | sketch on the parting face, `solid.extrude` cut at the vent depth (0.025-0.1 mm) and a deeper relief behind the land | nothing; a cut that shallow is exact in the model, but the machinist will cut it, not the model: the tool also prints the vent depth on the drawing note |
| Dowel pins and holes, ejector pin holes, bolt holes | `solid.hole` (`type`, `depth`, `targets`) and `solid.pattern.rectangular` or `solid.mirror`; pins as `solid.cylinder` bodies | nothing |
| Pouring basin, sprue, risers (gravity casting) | `solid.revolve` or tapered `solid.extrude` (basin and sprue), `solid.cylinder` with a `solid.sphere` top (riser), `solid.combine join` to the part before the mold cut | nothing |
| Silicone mold box, keys, pour spout, vents | `solid.bounding_solid` with a 12.7 mm `margin` (RESIN-BOX), `solid.split_body` at the parting plane, `solid.sphere` keys (join to one half, cut from the other), `solid.cylinder` cuts for spout and vents | nothing |
| Projected area (MOLD-CLAMP) | not available as a number: `inspect.silhouette` gives a pixel mask only | **projected area along a direction** as a number. Until then the tool computes it from its own mesh (the area of the part's shadow on the parting plane) |
| Volumes (MOLD-SHOT, CAST-MELT) | `inspect.measure` | nothing |

#### 6.3 Missing SolidCraft features (to file in SolidCraft, not here)

1. Split a body by a surface body of several faces (a stepped or curved parting surface).
2. Parting line from a pull direction (silhouette edges) and a parting surface run out from it.
3. Draft from a parting line, and split draft.
4. Per-face draft angle as data (not only a view colour).
5. Projected area along a direction, as a number.
6. A shrinkage feature that keeps the factor as a parameter (today a scale; it works, but the value is not tied to a material).

None of these blocks the first slice (flat parting plane, two halves), which uses only commands that exist.

### 7. Recommended tool shape and what is reused

A new crate `mold` beside `machinability`, with a CLI (`mold check part.step --process injection --machine morgan-g100t --material pp`, `mold make ... --out mold.json`) and an MCP server (`check_part`, `make_mold`), and later the same page as `machinability`.

Reused from `machinability`, as code that moves into a shared crate when the second user appears (the second user is the trigger; not before):

- `reader.rs` (STEP through the reader, `.solidcraft`/`.sc` through `solidcraft-cli`), `brep.rs`, `geom.rs` (mesh, ray queries, sampling);
- `access.rs` (faces a direction cannot reach: the undercut check for a pull direction, run once for each half's direction);
- `walls.rs` (wall thickness by rays: MOLD-WALL, MOLD-THICK, MOLD-RIB), `corners.rs` (inside corners: MOLD-CORNER), `angles.rs` (face angle against an axis: the draft measure);
- `rules.rs` and the `findings` crate (the shared form), `page.rs` and `render.rs` (the page and the picture), `mcp.rs` (the MCP shape);
- the rule table form and its source check (`source_checked`, `pages`, the docs table test).

New: the draft measure per face against the pull direction; projected area; the shot and clamp sums; the process, material and machine data; the script writer for SolidCraft.

### 8. Proposed sub-issues

Each one is a separate pull request with its own decision file.

1. **mold: rule table and data files with their sources.** Done means: `data/mold/rules.json`, `processes.json`, `materials.json`, `machines.json` hold the rules and rows of this file with source, `source_checked` and printed pages; a test fails on a rule that cites a book with no page; a test fails on a metal-into-silicone row that passes a pour temperature at or above the silicone's rated temperature, or a metal with no pour temperature (section 3, pewter row); the open source questions of section 10 are listed in the data as not checked.
2. **mold: part checks for injection (draft, undercut, wall, corners, ribs, thick sections).** Done means: a `mold check` CLI and MCP tool reads a part and a pull direction and gives MOLD-DRAFT, MOLD-UNDERCUT, MOLD-WALL, MOLD-WALL-UNIFORM, MOLD-THICK, MOLD-CORNER, MOLD-RIB findings in the shared form; test parts (made in SolidCraft scripts) with expected findings, as `machinability` has them; reuses the reader, ray casting and findings code.
3. **mold: shot, clamp and machine fit.** Done means: projected area on the parting plane and volumes are computed; MOLD-SHOT, MOLD-CLAMP, MOLD-FLOW and MOLD-SIZE fire against `machines.json` and `materials.json`; tests with hand-computed values for a part on the Morgan G-100T and the PIM-Shooter.
4. **mold: make a two-plate injection mold with a flat parting plane.** Done means: `mold make` writes a SolidCraft command script that `solidcraft-cli run` turns into two halves (shrunk cavity, optional draft step), sprue and nozzle seat for the chosen machine, runner, gate, vents, cold-slug well, dowels and ejector holes, block sized to the machine; the script runs under SolidCraft 0.58 in an opt-in lane and its STEP output is stored for CI as `machinability` does; a check that the two halves together leave exactly the shrunk part as void.
5. **mold: gravity casting molds (permanent mold, Zamak from a kiln, sand and plaster as reference).** Done means: the casting rules (CAST-*) as checks; `mold make --process gravity-permanent|zamak-gravity` writes halves with pouring basin, tapered sprue, runner, ingates, risers and vents sized by the rules, the shrink of the metal, and a melt-volume check against the crucible; test parts with expected findings.
6. **mold: silicone and epoxy molds (resin casting, epoxy tooling).** Done means: `--process resin-silicone` writes a mold box with 12.7 mm walls, split at the parting plane, keys, pour spout and vents (and the master's mold box as a body); `--process epoxy-tooling` writes the injection mold of sub-issue 4 with the epoxy's limits (service temperature against the material's melt, combined shrink, metal frame) as findings.
7. **mold: page and picture.** Done means: `mold render --page` gives the `machinability`-style page with the findings marked and a view of the mold pieces; no outside request.
8. **SolidCraft: features the mold tool needs.** Done means: the six items of section 6.3 are filed as SolidCraft issues (one each), each with the mold piece that needs it, and linked here; nothing is built in Labs.

### 9. Books and data sheets cited

Printed pages are given at each use. Editions as confirmed from the title or copyright page, unless noted.

- Bryce, D. M., *Plastic Injection Molding*, vol. I *Manufacturing Process Fundamentals* (1996), vol. II *Material Selection and Product Design Fundamentals* (1997), vol. III *Mold Design and Construction Fundamentals* (1998), SME. Years from the dated prefaces; the PDFs have no copyright page, so publisher and edition are not confirmed.
- Campo, E. A., *The Complete Part Design Handbook for Injection Molding of Thermoplastics*, Hanser, 2006 (no edition stated).
- Dangel, R., *Injection Molds for Beginners*, 2nd ed., Hanser, 2020 (edition and year from the file name only).
- Jones, P., *The Mould Design Guide*, Smithers Rapra, 2008.
- Malloy, R. A., *Plastic Part Design for Injection Molding: An Introduction*, 2nd ed., Hanser, 2010.
- Menges, G., Michaeli, W., Mohren, P., *How to Make Injection Molds*, 3rd ed., Hanser, 2001 (edition from the preface). Page 206: the section starts on p. 205, which has no number printed.
- Pruner, H., Nesch, W., *Understanding Injection Molds*, Hanser (edition and year not confirmed).
- Rees, H., Catoen, B., *Selecting Injection Molds: Weighing Cost versus Productivity*, Hanser, 2006.
- Rosato, D. V., Rosato, D. V., *Injection Molding Handbook*, 2000 (edition not confirmed; the PDF has no copyright page).
- Machine manuals and data sheets: as listed under sections 4 and 5.3.

Casting:

- ASM International, *ASM Handbook*, vol. 15, *Casting*, 1988 (D. M. Stefanescu, ed.). The library copy is a reflowed electronic copy without printed page numbers: cited by PDF page.
- ASM International, *Casting Design and Performance*, 2008.
- Campbell, J., *Castings Practice: The 10 Rules of Castings*, Elsevier Butterworth-Heinemann, 2004.
- Campbell, J., *Complete Casting Handbook: Metal Casting Processes, Techniques and Design*, Butterworth-Heinemann, 2011.
- Chastain, S. D., *Metal Casting: A Sand Casting Manual for the Small Foundry*, 2004.
- Ammen, C. W., *The Complete Book of Sand Casting*, Tab Books, 1979.
- Thomas, G., *Bronze Casting: A Manual of Techniques*, Crowood Press, 1996.
- McCreight, T., *Practical Casting: A Studio Reference*, revised ed., Brynmorgen Press.
- *The Hobbyist's Guide to Casting Metal*, 2nd ed.
- US Navy, *Foundry Manual*, 1958 (cited by PDF page).
- Batesville Products, *Design Guide for Aluminum Permanent Mold Casting*, 2024 (library PDF).
- Schwam, D. et al., *Gating of Permanent Molds for Aluminum Castings*, US Department of Energy and Case Western Reserve University, 2004 (library PDF).
- Nyrstar, *Zamak technical data sheet* (the sheet is dated November 2020; library file 2021), PDF p. 1; Nathan Trotter, *ZA-12 technical data sheet*, PDF p. 1.
- Web, read 2026-12-10: Mold Max 60, Smooth-On, https://www.smooth-on.com/products/mold-max-60/; Melting Low-Melting Pewter, Smooth-On, https://www.smooth-on.com/tutorials/casting-pewter-mold-max-60/melting-low-melting-pewter/; HT-7M silicone, Tekcast, https://tekcast.com/ht-7m-blue-silicone-9-x-1-set; Zamak 3 ingot, RotoMetals, https://www.rotometals.com/zamak-3-ingot-aluminum-4-zinc-96; ZA-12 mini ingots, RotoMetals, https://www.rotometals.com/zamak-za-12-mini-ingots-pack-of-12-1lb-each-free-shipping/; Gravity Casting Alloys, Eastern Alloys, https://www.eazall.com/gravitycasting.aspx.

Resin and epoxy (library data sheets): Sika EC-415, EC-433, EC-439 technical data sheets (2022) and epoxy casting systems flyer (2019); Smooth-On EpoxAcast 655, Mold Star 15/16/30, Mold Star Grey, Mold Max series, Mold Max 14NV/29NV, Mold Max 10T/15T/27T, Smooth-Sil series and Smooth-Cast 300 series technical bulletins (no printed pages: PDF pages). Web, read 2026-12-10: Low Volume Rapid Injection Molding with 3D Printed Molds, Formlabs, https://formlabs.com/white-papers/low-volume-rapid-injection-molding-with-3d-printed-molds/; Pressure Chamber, Smooth-On, https://www.smooth-on.com/products/pressure-chamber/; How To Vacuum Degas Silicone, Smooth-On, https://www.smooth-on.com/tutorials/vacuum-degas-silicone-mold-max-30/; Making The Clay Gasket, Smooth-On, https://www.smooth-on.com/tutorials/2-piece-core-mold-concrete-urn-example/making-the-clay-gasket/; Epoxy Casting Systems, Sika, https://usa.sika.com/en/industry/tooling-composites/epoxy-casting-systems.html.

### 10. Open points (need the owner or a later check)

1. **Pages to check again by text.** The pages were read from page images; a second reader should confirm Menges p. 447 (stripping table), Rosato p. 750 (the small-hole size limit was hard to read, about 1/4 in) and the editions marked "not confirmed" above, before `source_checked` is set in sub-issue 1.
2. **No book number for minimum text and feature size** (MOLD-TEXT rests on the service guides only).
3. **No source for flow length on hand and air machines.** The flow ratios are for production pressures; the tool will warn, not compute, until a source is found (for example a fill test on the owner's machine).
4. **Epoxy tool limits.** No data sheet gives an injection pressure limit or a life in shots for cast epoxy. The owner may want a test on a real machine, or accept the makers' figures (Mini-Jector up to 1,000 parts, HoliPress printed molds about 100).
5. **Which machine is the default.** The issue names the Morgan G-100T first; the owner decides the default machine of `machines.json`.
6. **Zamak by gravity.** No source here gives a gravity pour temperature or a mold preheat for Zamak 3 or 5, a minimum gravity wall for zinc, or a silicone rated above Zamak's melting point (387 C) with a number. The Zamak row of section 3 stays incomplete until a zinc producer's or casting handbook's page is found; the tool will refuse Zamak into silicone until then. The ASM Handbook vol. 15 pages are PDF pages of an electronic copy; a print copy would give printed pages. Campbell's critical ingate velocity (about 0.5 m/s) was found in the search but the page was not opened, so it is not used. CamCraftLabs#235 reports the Zamak pour temperature, preheat, pour rate and gravity wall as not known (OPEN-ZAMAK-GRAVITY) in the check and in `mold make`; see [235-mold-casting.md](235-mold-casting.md).
7. **Pewter into silicone: margin and pour per alloy.** The check passes a pour only below the silicone's rating (Mold Max 60, 294 C). The one pour figure found (about 290 C, low-melting pewter, Smooth-On) is 4 C under it, and no source gives a safe margin between pour and rating, or a pour temperature for the higher-melting pewter alloys (up to 293 C, McCreight p. 89). Until a source gives them, the tool passes only the low-melting pewter of the Smooth-On tutorial, refuses the rest, and says that the margin is not known; the owner may want a margin or a test pour.
8. **Sources not used.** Unger (Gastrow, 4th ed.), Olmsted and Davis, and Dubois and Pribble were not read (the last is too large for the page reader); Beaumont is not in the library. They can add pages to the same rules later.
