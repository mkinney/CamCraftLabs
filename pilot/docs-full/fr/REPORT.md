<!-- provenance: report of the full docs translation run (xlate-fr-job); made by the driver, our own text. -->
# CamCraft docs in French: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `322142d5cf`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/fr`, started from the pilot memory `pilot/docs-i18n/memory/fr`.
- Pages: `pilot/docs-full/fr/user-guide` and `pilot/docs-full/fr/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|
| docs/user-guide | 81 | 81 | 0 | 1 / 0 (1) | 0 / 1 (1) | 0 / 2 |
| site/content | 4707 | 4707 | 0 | 70 / 159 (228) | 14 / 41 (55) | 19 / 167 |

The first version of this table had 4697 accepted and 10 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English: the refused ones had been answered later in the run.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has one of these: a warning word, `only`, `not`, `never`,
  `cannot`, `must`, `no`, `without`, `unless`, `except`, `until`; an order word (`before`, `after`, `first`, `then`,
  `last`, `next`); an axis or an axis with a sign; a direction or side (`climb`, `conventional`, `clockwise`, `left`,
  `right`, `inside`, `outside`, `above`, `below`, `toward`); a sign; a limit (`limit`, `max`, `min`, `at least`,
  `at most`, `more than`, `less than`); `clamp`, `spindle`, `rapid`, `collision`, `crash`, `gouge`, `wrong`. That is
  2903 of the 5227 segments with words, in 36 parts of about 80, one reader for each part.
- **Test of the reader:** 23 faults (a lost "not", before/after, above/below, at least/at most, can/must and so on) were
  put into a copy of 4 parts. The same reader found 23 of 23. These faults are plainer than some real ones.

| Read 3 | A | B | Applied |
|---|---:|---:|---:|
| Named by the readers | 5 | 10 | 15 |
| Same faults in other segments, found by a search after the read | 4 | 14 | 18 |

Each correction was compared with the English before it was applied; one got other words than the reader proposed. All went
through `plan` and `apply`. A fresh reader then read the changed segments again and found nothing. Class A is not above 10,
so there was no fourth read.

- **A, "straight":** the singular *droit, droite* reads as the right-hand side ("enter through a straight side", "a
  straight edge" before a Left/Right choice, the lead-in for G41/G42). Now *rectiligne* or *plane*.
- **A, overrides:** "at a low feed and rapid override" said "a small correction", which can mean nearly full speed. Now the
  overrides are set low, as on the other pages.
- **B:** two additions that the English does not have; "gouges" as normal engagement; "step budget" (STEP facets) as a
  budget of steps or pitch; "nine" left in English.
- **Not a finding of the read:** `e2525274ecc70619` (the refusals of Rotary Guided) had its 12 whole messages in English
  only. Each now has the French after it in parentheses. This closes 12 of the glossary flags.

Not read a third time: the 2324 segments that the script did not list. This is not a native review.

## Glossary flags kept, with the reason

- `docs/user-guide` 8a137c394591fa81: "back to zero" is the 0 degree position of the rotary axes A and B, not the reference point the program measures from; "ramène A et B à zéro" is correct, "point zéro" or "origine" would suggest a work offset or a machine home return. (other sense: zero)
- `docs/user-guide` c85144cd74f0b426: "output path" is the file system location where the posted file is written, not the toolpath of an operation; "chemin de sortie" is correct and "trajectoire" would be wrong. (other sense: path)
- `site/content` 6d6b0356feb1c5ad: "tool library" here is the library file of another CAM program (Fusion 360, HSMWorks), which French CAM users call "bibliothèque d'outils"; "tableau d'outils" is the tool table of a CNC control, the wrong technical sense here. (other sense: tool library)
- `site/content` 955ab533f202d695: Here the tool library is the CAM program's own library; French CAM usage is "bibliothèque d'outils", while "tableau d'outils" is the tool table in the CNC control. (other sense: tool library)
- `site/content` 9d5628a20f2c3185: Here tool libraries are the library files of CAM vendors, "bibliothèque d'outils" in French; "tableau d'outils" is the tool table in the CNC control and would be wrong. (other sense: tool library)
- `site/content` c481c411aa2dc11f: Facing here is the milling task, listed with squaring, pockets and holes and apart from lathe; French says 'surfaçage' for face milling, while 'dressage/dresser' is facing on a lathe. (other sense: facing)
- `site/content` 3a12dc409447d4a8: The tool library here is the CAM program's library that is imported and exported, 'bibliothèque d'outils' in French; 'tableau d'outils' is the tool table in the CNC control, a wrong sense here. (other sense: tool library)
- `site/content` f179920751f54150: link: here a URDF link, a rigid body of the machine model, not a hyperlink or a CAM linking move, so 'lien' would be wrong and 'corps (« links » URDF)' is right. joint: here a URDF joint, a kinematic axis with a mechanical stop, which is 'articulation' in French; 'joint' would read as a seal or a we (other sense: link, joint)
- `site/content` db06a443fae43de9: "Project work datum" is the work coordinate zero (origine pièce) that the contour is programmed from, not a reference face or line on the part; "face/ligne de référence" would be the wrong technical sense. (other sense: datum)
- `site/content` 1fc876dddbe85cb4: 'turning rotary' is a rotary axis used for turning, not a table, so 'axe rotatif de tournage' is right; 'limits' covers every machine limit the program is checked against (travel, feed, spindle), so 'limites de course' would narrow it. (other sense: rotary, limits)
- `site/content` b4bdd31c7cf35052: 'Drill' is the axial drilling operation here, listed with turning; 'foret' is only the cutting tool, so 'perçage axial' is right. (other sense: drill)
- `site/content` 1ff0e4f58afa9f01: The segment is a list of post names; 'Wire EDM' is part of each product name and stays in English. (other sense: wire EDM)
- `site/content` ca308e0f3f1de122: 'rotary axis' is any rotary axis the machine file declares, in a table or a head; 'axe rotatif' is exact and 'table rotative' would narrow the refusal rule. (other sense: rotary)
- `site/content` 0a44881de2e01792: 'rotary axis' is the axis, not a table, so 'axe rotatif' is exact; 'rpm zero' is the number zero, not a reference point. (other sense: rotary, zero)
- `site/content` 3acb32973d3d229b: 'stated limits' are all the limits in the machine file, including spindle speed and power; 'limites de course' would mean axis travel only. (other sense: limits)
- `site/content` 79efa7162a8a2d76: 'rotary axis' is contrasted with a linear axis and its direction is set; 'axe rotatif' is exact and 'table rotative' would be wrong. (other sense: rotary)
- `site/content` bba726ef51784455: 'rotary' is a rotary axis of a trunnion or of a tilting head, and one can carry another; a head axis is not a table, so 'axe rotatif' is right. (other sense: rotary)
- `site/content` b8430a97b7961e4e: 'M92 Z datum' is a machine-coordinate Z reference position set by M92, not a reference face or line on a part; 'point de référence Z' is right and 'face/ligne de référence' would be wrong. (other sense: datum)
- `site/content` 15c4a1fabf3497d7: 'Spoilboard allowance' is the permitted cut depth into the spoilboard, not material left for a later operation; 'surépaisseur' would say the opposite. (other sense: allowance)
- `site/content` 618cc4f02e62f483: 'Through-cut allowance' is the 0.3 mm overtravel below the sheet (Z -18.3 mm), not material left on a surface; 'surépaisseur' would say the opposite. (other sense: allowance)
- `site/content` c7a68b3e9a53cfbe: "C rotary axis" is the machine's rotary axis, correctly "axe rotatif C"; "table rotative" would name a table that the English does not mention. (other sense: rotary)
- `site/content` 2e0889f5d8230233: This is wire EDM compensation for the wire offset, correctly "compensation par la commande"; the glossary words name a cutter or tool radius, and no milling cutter is used here. (other sense: compensation)
- `site/content` 80eaf9910edb5da8: 'rotary' is an adjective in 'rotary axis' here; 'axe rotatif' is the correct French term, and 'table rotative' would narrow it to a table (the axis can also be a head or a 4th-axis unit). (other sense: rotary)
- `site/content` 604604e065dcc015: Here 'datum' is a machine coordinate reference (the A pivot position and the point the work offset is set on), not a reference face or line on a part; 'face de référence' or 'ligne de référence' would be technically wrong, and 'référence' / 'décalages de référence' is correct. (other sense: datum)
- `site/content` 958187b8965d91ad: The English says 'rotary axis' (any rotary axis of the machine, table or head), which is 'axe rotatif'; 'table rotative' names only a rotary table and would narrow the statement. (other sense: rotary)
- `site/content` 6ee6e0528e224b22: 'Fraise à chanfreiner' is the standard French term for a chamfer mill; the glossary word 'fraise conique' also means a tapered end mill, a different cutter that this list of permitted tools does not include, so it would mislead here. (other sense: chamfer mill)
- `site/content` 59924df8fb4cc051: "block" is a verb here (warnings stop the post), correctly translated "bloquent"; the glossary noun "bloc" means an NC program block. (other sense: block)
- `site/content` 5c9f400a21574d1d: "air entry" is an entry (declaration) for air in the machine file, not the tool entering the material; "entrée d'air" would read as an air inlet, so "le fichier ne déclare pas l'air" stands. (other sense: entry)
- `site/content` d2596246bb695da5: tool library: here it is the CAM app's own tool library, in French 'bibliothèque d'outils'; the glossary word 'tableau d'outils' means the tool table of the CNC control, so it would name the wrong thing. (other sense: tool library)
- `site/content` da2ebc93968269fa: "the other required checks pass" is the verb "to succeed" (réussissent), not a tool pass; "passe" would be wrong here. (other sense: pass)
- `site/content` 5840e9c1308d261a: "welds" is the mesh operation of merging coincident vertices, a verb (il soude), not a metal weld joint or weldment feature; "soudure" would suggest a real weld. (other sense: weld)
- `site/content` 679fda38b2b13ba8: facing is listed with squaring and pockets, so it is face milling: French says surfaçage; dressage/dresser is the lathe word for facing and would be wrong here. (other sense: facing)
- `site/content` 2589455e59dd10fd: round is the adjective (circular) in 'round bar' = barre ronde; arrondi/arrondir means a convex fillet or rounding an edge. (other sense: round)
- `site/content` 0000632d7e136712: round is the adjective (circular) in 'round bar' = barre ronde; arrondi/arrondir means a convex fillet or rounding an edge. (other sense: round)
- `site/content` ee6f2feb220b36e5: Here clamp is the rotary axis clamp (brake) of the 4th axis and its M-code, not a device that presses the work down; 'bride' would name a workholding clamp, so 'blocage de l'axe' / 'dispositif de blocage' stands. (other sense: clamp)
- `site/content` 03b77aae04dbfdfa: "travels" is a verb here (the tool centre moves from X-0.9 to X-0.4), correctly "se déplace"; "course" is the noun for how far an axis can move. (other sense: travel)
- `site/content` 37172ea19507ca3c: "does not run true" describes the state of the bar (runout), which is "ne tourne pas rond" in French; "dégauchir" is the action of truing up a part and would change the meaning. (other sense: true)
- `site/content` 0549d9af614034b6: "Pocket" occurs only as the app command in the menu path "2D tab > Pocket", which stays in English in bold; the feature itself is called "recess" in the English and is correctly "évidement". (other sense: pocket)
- `site/content` 1f714edf0da1517c: Here the tool library is the CAM app's own library, which can be exported to a file; "bibliothèque d'outils" is the usual French CAM term, while "tableau d'outils" reads as the tool table of the CNC control. (other sense: tool library)
- `site/content` f512a6a1408a350b: Here the tool library is the one browsed in the app's Tool library window; "bibliothèque d'outils" is the usual French CAM term, while "tableau d'outils" reads as the tool table of the CNC control. (other sense: tool library)
- `site/content` 0714c0f7f6d08f02: "Rotary operation" is a type of operation that machines about a rotation axis, not the device; "table rotative" would wrongly limit it to a rotary table, and "opération sur axe rotatif" is the correct sense. (other sense: rotary)
- `site/content` 7269d179f362709b: "tableau d'outils" is the tool table of a CNC control; here the text means the CAM app's tool libraries (.camtools files that are imported and exported), which French CAM users call "bibliothèque d'outils", so the glossary word has the wrong technical sense. (other sense: tool library)
- `site/content` 1a362ffef5dfdbbf: Facing a block is a milling operation here: French says 'surfaçage'; 'dressage/dresser' is the lathe term for facing the end of a turned part. (other sense: facing)
- `site/content` 7ca2575eaa070f3a: 'Stock' here is the allowance left on the walls for the final pass, which is 'surépaisseur'; 'brut' would mean the raw block itself. (other sense: stock)
- `site/content` b677f7c8c4af3c5d: "foret à pointer" is the exact French term for a spot drill; the glossary word "foret à centrer" names the center drill with a pilot tip, which is a different tool. (other sense: spot drill)
- `site/content` f2b4bd1ed5050751: The English says sheet stock in general and does not say metal; "tôle" means sheet metal only and would exclude wood or plastic sheet. (other sense: sheet)
- `site/content` 8a4bc90707a9792d: This is the tool library of the CAM program, "bibliothèque d'outils" in French; "tableau d'outils" is the tool table of the CNC control. (other sense: tool library)
- `site/content` 73343739a1455e10: This is a CAM tool library imported from another system, "bibliothèque d'outils" in French; "tableau d'outils" is the tool table of the CNC control. (other sense: tool library)
- `site/content` 336cbcdfff6b7b99: "limits" here means the limits of the machine in general (axes, spindle or wire, tool changer, rotary table), not only axis travel; "limites de course" would narrow the sentence. (other sense: limits)
- `site/content` 5454d1d121c85f09: "rotary A and B" are axes with travel limits, so "axes rotatifs" is right; "table rotative" names the device, and a B axis can also be in the head. (other sense: rotary)
- `site/content` f6cde87aa1a6539c: The English says "rotary axis", which is "axe rotatif"; "table rotative" is the device and would narrow the kinematics statement to tables. (other sense: rotary)
- `site/content` 288a4522a089632f: "Tool library" is the WinMax library stored in the .TCM file, "bibliothèque d'outils" in French; "tableau d'outils" means a tool table, as on Heidenhain controls, and would name another thing. (other sense: tool library)
- `site/content` 8bb5c9a4cc6aa747: "Rotary layout" is the arrangement of the machine's rotary axes (which axes, where they sit), not of a rotary table; "axes rotatifs" covers table and head axes. (other sense: rotary)
- `site/content` 55d0e29ae40b5485: 'rotary axes' are machine axes in the table or the head; 'table rotative' would name only a table, 'axes rotatifs' is correct (other sense: rotary)
- `site/content` fe72c392f3a966e6: 'rotary axes' are the axes themselves, not a rotary table; 'axes rotatifs' is correct (other sense: rotary)
- `site/content` 395e907ea04d626e: 'rotaries' means two rotary axes, which can be in the head; 'table rotative' would be wrong (other sense: rotary)
- `site/content` f04bf36225f7c833: list of CamCraft operation names, which stay in English (other sense: rotary, parallel, offset)
- `site/content` 80392cf59754c43a: list of CamCraft operation names, which stay in English (other sense: parallel, multi-axis, rough, deburr)
- `site/content` ef9edc408c9582db: 'rotary axis' is a machine axis, not only a table; 'axe rotatif' is correct (other sense: rotary)
- `site/content` d3f5282af855597f: the machine files state a rotary axis, not a rotary table; 'axe rotatif' is correct (other sense: rotary)
- `site/content` 0a8dd4679ada05b7: 'rotary axes' are the axes themselves, not a rotary table; 'axes rotatifs' is correct (other sense: rotary)
- `site/content` d1a9635b310bc524: 'rotary' is an adjective for moves here; 'mouvements rotatifs' is correct, a table is not meant (other sense: rotary)
- `site/content` 2bbb6e56a2c9645f: 'tilting rotary' is a rotary axis that tilts the tool, in the head or the table; 'table rotative' would be wrong (other sense: rotary)
- `site/content` b548ae6077af7f1d: 'rotary letter' is the address letter of a rotary axis (A, B, C), not a table (other sense: rotary)
- `site/content` 7738f2fb9e8c6eaf: 'that rotary's travel' is the travel of a rotary axis, in the head or the table; 'axe rotatif' is correct (other sense: rotary)
- `site/content` 8247571b84abeb5d: 'a lone rotary about X' is a single rotary axis around X; 'axe rotatif' is correct, a table is not stated (other sense: rotary)
- `site/content` d0ab420c2ab0b901: 'Rotary Flow' is an operation name, which stays in English (other sense: rotary)
- `site/content` f7ec273446bd0e96: 'joint angles' are the kinematic axis angles of the tilt chain; 'angles articulaires' is the correct term, not an assembly joint or a weld joint (other sense: joint)
- `site/content` 2c33576908627e14: The rotary here carries the head (tilt-head), not the work; 'table rotative' would be wrong, 'axe rotatif' is correct. (other sense: rotary)
- `site/content` dc59ff3b26603fb8: The tilting rotary is any tilting rotary axis, in the table or in the head; 'table rotative' would narrow it to a table, 'axe rotatif' is correct. (other sense: rotary)
- `site/content` 84852c1c36e7be81: The angle and travel limit belong to a rotary axis (A, B or C), not to a table as a device; 'table rotative' would narrow it, 'axe rotatif' is correct. (other sense: rotary)
- `site/content` 93dc0a3245e76c29: "overlap" is a verb here: two guide chains cover the same stretch of the axis, not a closed cut continuing past its start; "se recouvrent" is the correct verb. (other sense: overlap)
- `site/content` 62d13a39f2f37367: "rotary" is an adjective in "rotary axes" (any rotary axis, of table or head, since the tool or the part is oriented); "axes rotatifs" is correct and "table rotative" would wrongly limit it to a table. (other sense: rotary)
- `site/content` 3cebcf0cc2fee6b9: This is a milling page (indexed 3+2): face milling is 'surfaçage'; 'dressage/dresser' is the lathe facing word and would be wrong here. (other sense: facing)
- `site/content` 5219e3c6cc9315ce: 'Joint angles' are the angles of the machine's rotary axes in the kinematic chain: 'articulation' is right; French 'joint' means a seal or a weld joint. (other sense: joint)
- `site/content` 8e3704920edbd0d0: Here 'rotary' is a rotary axis whose direction the machine file states (it may be in the head), not a table; 'axe rotatif' is right and 'table rotative' would be too narrow. (other sense: rotary)
- `site/content` b042c1f455d5312a: Here 'rotary' is an axis with a letter, rotary words and a direction (-X), and it may tilt the head; 'axe rotatif' is right and 'table rotative' would be wrong. (other sense: rotary)
- `site/content` 3be43381ac2e08ef: 'Rotary layout' is the arrangement of the rotary axes (A about X, AC), not of a table; 'disposition d'axes rotatifs' is right. (other sense: rotary)
- `site/content` dcaabc2dc3e9c61d: 'round' is the adverb in 'runs once round the part' (fait une fois le tour), not a fillet or a circular shape; 'cycle' is in 'cycle time' (temps de cycle), the machining time of the part, not a built-in control routine (cycle fixe). (other sense: round, cycle)
- `site/content` a0ff88bc70fec873: infeed here is the radial depth of cut per level in rotary roughing, not the stepping into a thread or groove; "avance en plongée" would read as a plunge feed rate, so "prise de passe" stands. (other sense: infeed)
- `site/content` af51598d694ffbdf: "round bar" is the adjective (circular section), correctly "barre ronde"; "arrondi" is a convex edge fillet and would be wrong here. (other sense: round)
- `site/content` 52a29dd0ac8e3318: The tool library here is the CAM program's own library, in French "bibliothèque d'outils"; "tableau d'outils" is the tool table of a CNC control, the wrong technical sense. (other sense: tool library)
- `site/content` 0f859b1308eb6589: "round bar" and "round blank" use the adjective (circular section), correctly "barre ronde" and "flan rond"; "arrondi" is a convex edge fillet and would be wrong here. (other sense: round)
- `site/content` 0d11a70f37a4c3f7: "Joint positions" are the positions of the machine axes (kinematics), not an assembly relation or a weld joint; "positions des axes de la machine" is right. (other sense: joint)
- `site/content` bc8c1491c7791cb8: "Rotary travel" is the travel of the rotary axes, which can also be in the head; "table rotative" would wrongly limit it to a table. (other sense: rotary)
- `site/content` 9bcdafae32b08022: "Joint solver" solves the A/B machine axis positions, not an assembly or weld joint; "rotary dynamics" is that of the rotary axes, not only of a rotary table. (other sense: joint, rotary)
- `site/content` e199c01b4cdd3eec: The segment lists operations (drilling, boring, probing); "foret" and "palpeur" name the tool and the sensor, not the operations. (other sense: drill, probe)
- `site/content` e9060d78ffeec60e: "an operation's part of the timeline" means a portion of the timeline, not a workpiece; "partie" is right and "pièce" would be wrong. (other sense: part)
- `site/content` ea0d5d193b5a1493: "Probe" is the name of an operation kind in the app, and "Probing" is the page title for the process ("Palpage"); neither means the touch sensor "palpeur". (other sense: probe)
- `site/content` 65648ca585cf5bbe: "cuts a finish sequence" is a verb meaning that the operation runs the sequence; "couper une séquence" would read as interrupting it, so "exécute une séquence de finition" is right. (other sense: cut)
- `site/content` 43bf9d5678a96d1f: "two tabs that overlap" is a verb for two tabs covering the same place, not the distance a closed cut continues past its start; "se chevauchent" is correct. (other sense: overlap)
- `site/content` a7a226cffd7bb61a: "sheet part" is a CAD part made of surfaces with no thickness, so no level shows material; it is not sheet metal stock, and "tôle" would be wrong. "pièce surfacique, sans épaisseur" is correct. (other sense: sheet)
- `site/content` 0cabc366e99e122f: "in equal parts" means equal portions of the radial distance, not a workpiece; "par parts égales" is correct and "pièce" would be wrong. (other sense: part)
- `site/content` 556480b0b82ae924: 'Corner relief' here is extra clearance cut into a pocket corner of the part; 'détalonnage' and 'dépouille' mean the clearance behind a cutting edge (or draft), so 'dégagement d'angle' is the correct term. (other sense: relief)
- `site/content` a8e839f2453d2fba: 'Cuts from air' means the tool enters the cut from empty space outside the stock; 'passe à vide' is a pass that removes no material, so it would be wrong here, and 'depuis le vide, hors de la matière' says the right thing. (other sense: air)
- `site/content` d04a94c7745146ca: 'Drill' here is the name of the operation, kept in English and glossed 'perçage'; 'foret' is only the cutting tool, so it would be wrong for the operation. (other sense: drill)
- `site/content` 59fc2fb4afc636c6: "A point that passes" is a verb: the point passes the checks and is accepted ("Un point accepté"); it is not a tool pass (passe). (other sense: pass)
- `site/content` b3a8c37f70b674b2: "reaches past" is a verb for the area extending beyond the stock edge (s'étend au-delà), not tool reach (portée); "air" is the empty space outside the stock, not an air-cutting pass (passe à vide). (other sense: reach, air)
- `site/content` 62ed92d0bc28cb04: "in air" says where the outer edge of the area lies, in the empty space outside the stock (dans l'air, hors du brut); it is not a tool move at feed (passe à vide). (other sense: air)
- `site/content` b2688729327d177d: "zero is permitted" is the numeric value 0 of the distance field, not a reference point; "point zéro" or "origine" would be wrong, "la valeur zéro" is right. (other sense: zero)
- `site/content` 12514f8ba73a089e: "2D Adaptive" and "Adaptive" (beside Zigzag) are names of the operation and its pattern in the app, which stay in English; the text does not use the word as a plain adjective. (other sense: adaptive)
- `site/content` 5455083301c61d3e: "finishes with a lap" is the verb "ends with", not a finishing pass; "se termine par un tour" is right, and "finition" would claim a finishing pass the English does not state. (other sense: finish)
- `site/content` 4e65402a7cddf817: The tool library here is the library of the CAM app, in French "bibliothèque d'outils"; "tableau d'outils" is the tool table of a CNC control, so it would be the wrong technical sense. (other sense: tool library)
- `site/content` 66e3298033a17271: "block" is a verb here (can block posting = prevent it), correctly "bloquer"; the glossary word "bloc" is the noun for an NC program block. (other sense: block)
- `site/content` f7dcbfba8e3cf529: 'Chamfer' occurs only in the operation name 2D Chamfer, which stays in English. (other sense: chamfer)
- `site/content` ad4050ea69bd7f3e: 'round' is the adjective 'circular' (a round pocket), so 'circulaire' is right; 'arrondi' is a fillet on an edge and would be wrong here. (other sense: round)
- `site/content` 9707e15f8aef2fea: Here 'infeed' is the radial depth taken per pass in thread milling; 'avance en plongée' reads as an axial plunge feed, so 'pénétration radiale' is right. (other sense: infeed)
- `site/content` cc20125e4a296f79: Here 'infeed' is a radial depth in mm limited by the thread depth; 'avance en plongée' reads as an axial plunge feed, so 'pénétration radiale par passe' is right and matches the field label. (other sense: infeed)
- `site/content` e30b908c66294be9: drill: "Drill" is the name of the CamCraft operation, kept in English and glossed "perçage"; "foret" is only the cutting tool and would be wrong here. (other sense: drill)
- `site/content` 0b9fe0ce12b7bbc5: bore: "Bore" is the name of the operation, kept in English. minor diameter: this is the internal thread of a tapped hole, where the minor diameter is at the crest ("diamètre intérieur"); "fond de filet" is the root, which is the major diameter there, so the glossary word would give a wrong drill siz (other sense: bore, minor diameter)
- `site/content` bbb9beec7a18d97f: drill, thread: "Drill" and "Thread" are names of CamCraft operations, kept in English; not the tool "foret" and not the thread form "filet/filetage". (other sense: drill, thread)
- `site/content` 615710fcae0dfe08: 'reaches' is a verb here (a tolerance value reaches the scallop ceiling; no surface comes within one ball radius of the depths), not the usable length of a tool or the travel of an axis; 'atteint' and 'n'arrive à moins de' are right, 'portée' would be wrong. (other sense: reach)
- `site/content` aa7835c37ccb9b4c: The tool library here is the CAM program's own library, in French 'bibliothèque d'outils'; 'tableau d'outils' is the tool table in the CNC control, so the glossary word has the wrong technical sense. (other sense: tool library)
- `site/content` a93f4cb4c86f3325: 'Stated machine limits' means the limits declared for the wire machine in general, not only axis travel; 'limites de course' would narrow the check to travel, so 'limites indiquées pour la machine' stands. (other sense: limits)
- `site/content` 274195dc5a3db251: Here "datum" is the program zero (work origin) checked with travel and offsets before cutting, not a reference face or line on the part; "origine de référence" is correct and "face/ligne de référence" would be wrong. (other sense: datum)
- `site/content` 2a5ebcbd230603e1: "lead" is the wire EDM lead-in move from the threading hole to the wall; "pas" / "hauteur du pas" is the lead of a screw thread and would be wrong. "amorce" stands. (other sense: lead)
- `site/content` 37e2a3f938d702a5: "lead" is the wire EDM lead-in move between hole and punch; "pas" / "hauteur du pas" is the lead of a screw thread and would be wrong. "amorce" stands. (other sense: lead)
- `site/content` a300c85c3a6c75b4: "lead" is the radial wire lead-in move, not a thread lead ("pas"); "parallel" is an adjective for straight sides parallel to X or Y, not a raster toolpath ("passes parallèles"). (other sense: lead, parallel)
- `site/content` 816d00e94844b902: "tool library" is the library in the CAM app; "tableau d'outils" is the tool table of a CNC control and would point to the wrong place. "bibliothèque d'outils" is the usual CAM term and stands. (other sense: tool library)
- `site/content` 008a66b421a9421f: Allowance here is the distance the wall may still move (undersize less spark gap), not material left for a later operation; 'surépaisseur' would be wrong, 'marge de déplacement' is right. (other sense: allowance)
- `site/content` 9759e91e0a774326: 'The allowance left' is the remaining permitted electrode move (undersize less spark gap less move), not stock left on the wall; 'surépaisseur restante' would tell the reader that material remains. (other sense: allowance)
- `site/content` dacf657e614d26fb: The allowance refusals are refusals of a move larger than the permitted one (undersize less spark gap), not about stock left for a later operation; 'surépaisseur' would be wrong. (other sense: allowance)
- `site/content` fdaa1ccdb42d71f6: "allowance" here is the sideways move the side burn may make (electrode undersize minus spark gap, as the two items below it say), not material left on a surface; "surépaisseur" would be the wrong technical sense, and "marge de déplacement disponible" is right. (other sense: allowance)
- `site/content` 4831e0a629b2c417: "cut" occurs only inside the quoted program messages ("plasma cutting work", "cuts only plasma operations"), which stay in English; the prose has no "cut" to translate. (other sense: cut)
- `site/content` 749bfd7698ee75c2: "spindle" occurs only inside the quoted program message ("a plasma torch turns no spindle"), which stays in English; the prose has no "spindle" to translate. (other sense: spindle)
- `site/content` 4e49f787bf1ee3a1: Already uses the glossary word family: "la saignée décalée du côté chute" is the participle of décaler (décalage), the correct parallel-shift sense; the checker missed the verb form.
- `site/content` 352772e35cf07f50: Already uses the glossary word family: "laisse la commande le décaler" is the verb of décalage, matching the English verb "offset it"; the checker missed the verb form.
- `site/content` 78567176cf274d26: The whole segment is quoted text that the program prints, so it stays in English; kerf and part have their glossary sense, but the quote is not closed in this segment, so a French gloss would land inside the printed text.
- `site/content` f62c276076233d34: 'round' is the adjective 'circular' (round wall or rim), correctly 'ronde'/'rond'; 'arrondi' would mean a filleted or rounded-over edge. (other sense: round)
- `site/content` 80521adc53e4c5c7: 'round' is the adjective 'circular' (vertical round wall of a bore or boss), correctly 'ronde'; 'arrondi' would mean a fillet, which this message refuses. (other sense: round)
- `site/content` b91bd94eaad8b3a4: Here infeed is the axial depth taken per roughing rung, a distance; 'avance en plongée' reads as a plunge feed rate, so 'pénétration axiale' stands. (other sense: infeed)
- `site/content` d34fb482c0014fbb: Here infeed is the radial depth taken per rung, a distance; 'avance en plongée' reads as a plunge feed rate, so 'pénétration radiale' stands. (other sense: infeed)
- `site/content` 51bf204404250fec: The glossary word has the wrong technical sense: 'avance en plongée' is a plunge feed (rate), while the French turning term for how the tool steps into the cut is 'pénétration'. (other sense: infeed)
- `site/content` a6b28efeb9f9fccf: The glossary word has the wrong technical sense: alternating infeed is a threading infeed method, in French 'pénétration alternée'; 'avance en plongée' means a plunge feed (rate) and would mislead. (other sense: infeed)
- `site/content` 8a1e1a5851add092: infeed here is the depth the tool advances into the thread per pass, a length that must be positive; 'avance en plongée' reads as a plunge feed rate, so 'pénétration par passe' is the correct threading term. (other sense: infeed)
- `site/content` 0ec526c6a8c6e104: the form gauge here is the cutting tool with a ground crown that sinks the form, not a measuring tool; 'calibre' or 'jauge' would name a measuring instrument, so 'outil de forme' stands. (other sense: gauge)
- `site/content` fd4ed86e9b255094: solid is an adjective here (material on the axis, no hole), not a closed volume body; 'plein' is correct, while 'solide' would read as sturdy or as a CAD body. (other sense: solid)
- `site/content` c66c95d7cfbb422f: the translation already uses the glossary word in its verb form: 'rien à aléser' (twice) is the verb of 'alésage' and matches the English verb 'to bore'; the checker missed it.
- `site/content` c4ca0036c56756e1: datum here is the work datum, a point given as X Y Z (default: the C platter centre), so 'point de référence' is right; 'face de référence' and 'ligne de référence' name a surface or a line and would be wrong. (other sense: datum)
- `site/content` d19402fb9ee4d5e9: "Rotary words" are the NC address words of the rotary axes (values in millidegrees), not a rotary table; "mots d'axe rotatif" is correct and "table rotative" would be wrong. (other sense: rotary)
- `site/content` fa8f220929606851: "Rotary words" are the NC address words of the rotary axes in a record, not a rotary table; "mots d'axe rotatif" is correct and "table rotative" would be wrong. (other sense: rotary)
- `site/content` fb99e07c77c4ff6b: "rotary" here is an adjective for the feed limit of any rotary axis (table or head, in degrees/min); "table rotative" would wrongly limit it to a table, and "axe rotatif" is the correct term. (other sense: rotary)
- `site/content` 2786b537ee1d88f6: "path" here is a file path (log, trace and program files), not a toolpath; "chemin" is correct and "trajectoire" would be wrong. (other sense: path)
- `site/content` 1021963a33455618: "est décalé" is the verb form of the glossary word "décalage" (parallel shift), which is the sense here; the checker missed it because the English is also a verb ("is offset by").
- `site/content` 68aaf4d0f831edc6: "A Drill" is the CamCraft Drill operation with a selected cycle, not the tool; "foret" names only the tool, so "opération de perçage (Drill)" is correct. (other sense: drill)
- `site/content` c494ddb96f51b0ae: Facing here is the milling Face operation working down Z levels to Cut Z; French says 'surfaçage' for that, while 'dressage/dresser' is the lathe term for facing an end. (other sense: facing)
- `site/content` 284d5e064d46982c: The limits here are the taper limits needed for a wire EDM taper edit, named together with the wire guides, not the maximum travel of the machine axes; 'limites de course' would be wrong. (other sense: limits)
- `site/content` 8c800f46cbb9bc7e: Sodick here is a wire EDM control, so the compensation is for the wire, not a cutter; 'compensation du rayon de l'outil' and 'compensation de fraise' are milling terms, and plain 'compensation côté commande' is correct. (other sense: compensation)
- `site/content` c0dfc4d273410842: "any part of the stock" means a portion of the stock, not a finished workpiece; "partie" is right and "pièce" would be wrong. (other sense: part)
- `site/content` 4f07c066e2a3126e: "treated as zero" means the numeric value 0 of the remaining stock, not a reference point; "égal à zéro" is right. (other sense: zero)
- `site/content` 9c9a20070cce2e17: "Setup > Stock" is the name of an app page path and stays in English; it does not name a clamping of the work. (other sense: setup)
- `site/content` 4761a791a45ae56a: 'rotary' here is the kind of machining work (rotary-axis work) in a list of operations, not the table as a device; 'travail sur axe rotatif' is exact, 'table rotative' would narrow it to one device. (other sense: rotary)
- `site/content` 911364b45dc1a643: 'Rotary axes' are the machine axes (A, B, C), which can also be in the head; 'axes rotatifs' is the correct term, 'table rotative' names only a table. (other sense: rotary)
- `site/content` e46baf2ce6b85c7e: 'rotary travels' are the travel limits of the rotary axes in degrees, for tables and heads; 'courses des axes rotatifs' is correct, 'table rotative' would leave out tilting heads. (other sense: rotary)
- `site/content` f6ec5c8b6d1d9737: 'rotary axis' is the axis with a direction vector, not a table; 'axe rotatif' is the correct term, and 'table rotative' would be wrong for the vector of an axis. (other sense: rotary)
- `site/content` 013bf1aa3e52071d: 'round edge' is a circular edge whose centre can be picked, so 'arête circulaire' is right; 'arête arrondie' would mean a filleted (rounded-off) edge. (other sense: round)
- `site/content` 5ba8f80bc279cd4a: "tableau d'outils" is the tool table in the CNC control; here the tool library is a window of the CAM program that also lists holders, which is "bibliothèque d'outils" in French CAM usage. (other sense: tool library)
- `site/content` 3eaf69c2e11aa0cd: Here the stick-out is added to the gauge length, so it is the holder's length from the gauge line to its nose, not the whole tool length; "longueur d'outil" already includes the stick-out and would count it twice. "longueur de jauge" stands. (other sense: gauge length)
- `site/content` b88ddbaec3b11ced: 'cutting part' is the cutting portion of a tool, not a workpiece, so 'pièce' would be wrong; 'taper mill' is a cutter type whose French name is 'fraise conique', the adjective of 'cône', not a taper dimension or a spindle cone. (other sense: part, taper)
- `site/content` 063b7502208ffed3: 'fits' is a verb here: the shank size is compatible with the selected clamp; 'convient au' says this, while 's'ajuste' can be read as the shank adjusting itself and 'ajustement' is a tolerance fit on a drawing. (other sense: fit)
- `site/content` e68dce76ac0859ff: The tool library here is the CAM program's own library of tools and assemblies, 'bibliothèque d'outils'; 'tableau d'outils' names the tool table of a CNC control and would mislead. (other sense: tool library)
- `site/content` 1706ce0ba19d5b2e: This is the Tool library window of the CAM program, 'bibliothèque d'outils'; 'tableau d'outils' names the tool table of a CNC control and would mislead. (other sense: tool library)
- `site/content` cb56936ecb42a1f2: 'round' describes a bore with a circular section, 'alésage rond'; 'arrondi' means a fillet or rounded edge and would be wrong for a bore. (other sense: round)
- `site/content` 8c6f13abb552d84f: The English means the tool library file of the CAM app; "tableau d'outils" is the tool table in the CNC control, so "bibliothèques d'outils" is the correct term here. (other sense: tool library)
- `site/content` 4fcf5f959fd61298: The English means Hurco WinMax XML library files imported into the CAM app; "tableau d'outils" is the tool table in the CNC control, so "bibliothèques d'outils" is the correct term here. (other sense: tool library)
- `site/content` cddb41728d84ac5e: The English means the gauge length value stored in the library; "longueur d'outil" is the tool length offset sense (glossary note) and would be confused with the plain tool length, so "longueur de jauge" stands, as elsewhere on this page. (other sense: gauge length)
- `site/content` 26dc4a4c813ff4c1: "clamp" is a verb here (the vise jaws clamp across Y or X), correctly "serrent"; the glossary row means the clamp as a device (bride), and no such device is in this text. (other sense: clamp)
- `site/content` 91d701a2e5ab766d: "through-cut allowance" is how far the cut goes past the sheet into the spoilboard, correctly "dépassement"; the glossary row means material left on a surface (surépaisseur), which would say the opposite. (other sense: allowance)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 886 uses, 758 ok, 122 other sense, 6 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 12398 uses, 11126 ok, 1264 other sense, 8 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 95 | 406 | 3160642 | 3431420 | 1046238 | 23.45 | 96 |
| glossary | 76 | 306 | 382513 | 960748 | 51011 | 4.27 | 11 |
| read1 | 95 | 380 | 2149074 | 2727645 | 191588 | 21.57 | 27 |
| read2 | 95 | 380 | 2049207 | 2706444 | 120701 | 19.35 | 21 |
| read3 | 36 | 72 | 1071655 | 90355 | 56701 | 9.73 | 9 |
| retry | 19 | 76 | 136170 | 288068 | 16328 | 0.74 | 2 |

Wall time: 2026-12-23 08:36 PST to 2026-12-23 09:43 PST. List price is what the tokens would cost on the API; the run used a subscription.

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
| 2, all 203 segments | 0 / 10 / 13 / 3 |
| 3, 42 safety paragraphs | 1 / 1 / 0 / 0 |
| 4, final pass | 0 / 2 / 0 / 0 |

Class A:

- `49a91850`: Lead ('hauteur du pas') reads as the pitch: a quarter pitch instead of a quarter lead, so too little free space expected below the part.

Class B:

- `54bd2f2c`: Z stop (end of travel) read as a workholding stop (butée); 'reader' of the program read as the human reader.
- `a2b06200`: Floor or wall cannot be told from air (empty space); draft said from an air pass.
- `fa5dcdbb`: Lead covers lead-in and lead-out: exit leads seemed unchecked; rotary is the axis, not only a table.
- `8cc602e6`: Heights still mean the radial distance only; draft said they remain the radial part.
- `f9e704d4`: Rotary held means the rotary axis stands still, not a table being held.
- `5b4707d5`: Lead angle was the relief angle; 'trou ponté' unclear; 'reads incomplete' is the state shown.
- `49a91850`: Thread pitch was given as tooth pitch, and thread lead as feed per revolution.
- `5110f30f`: Still in solid means in uncut material, not in a CAD solid.
- `5fe489ae`: Side-on setup means the part is turned onto its side; draft read as clamped by the side.
- `2aa76d08`: A clamp device was added to the verb; 'held with its distance' did not say the post is blocked.
- `6e35c899`: 'rectiligne' means linear, so a steep linear ramp seemed excluded from this case; the English means not straight down (vertical).
- `54bd2f2c`: an M code for a clamp is any clamping of the machine, not the strap clamp of a part.
- `5fe489ae`: 'field engine' is the height-field simulation.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 945 uses, 767 ok, 123 other sense, 55 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 13717 uses, 11992 ok, 1311 other sense, 414 violations.
- Violations in the segments of this run: 0.

Open for a native reader: *Passe à vide* for a spring pass can read as an air cut. *Table rotative* for "rotary" is the glossary word, but a rotary can be a head.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/fr.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/fr.md`, and the user-guide pages were rebuilt from `485ba2026f`.

No correction came out of the meaning read; pages were rebuilt at `485ba2026f` and checked.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 954 uses, 774 ok, 125 declared another sense, 55 violations.

This is not a native review. Tokens and time were not recorded.
