---
issue: 1295
summary: "The Make it page: one way to make a small part on one sheet; speeds, layers and bars only from pages that were opened, started at half speed and a quarter of the depth; a part that cannot be held or reached gets no steps; the JSON form machinability-worksheet/1"
---

<!-- provenance: decision record for CamCraftLabs#1295; our own text. -->
## CamCraftLabs#1295 - The Make it page

**Decided.**

- *One way, and no choices.* A block thicker than the part is held at its bottom; the top, the outline, the pockets and
  the holes are cut from one side; the part is turned over and the rest of the block is cut off. Other sides follow.
- *It stops rather than guess.* With a finding that cannot be made or is unsafe, no end mill that fits, an outline deeper
  than `max_depth_ratio` times the end mill, a block wider than the vise, or no known hold, the page has no steps, no
  tools and no bar to buy, only what to solve first (`ready` is false).
- *A hold is only what the page can show.* It knows a vise with plain jaws, V jaws, a chuck or a collet, and soft jaws;
  tape, glue, vacuum, step jaws, clamps and screws through the part's own holes are no hold here. What the jaws touch is
  measured on the metal with rays, and not taken from the outer limits of two faces. It is no hold when
  - less than `min_grip` of the height is touched, 2.5 mm under the cut; a height counts when the jaws touch at least
    half of the longest line there,
  - less than two thirds of the way from jaw to jaw is metal, and less than a third of the contact has metal all the way,
  - over 5 % of what is cut stands out over nothing by more than 3 times its own thickness, or beside the jaws by more
    than they are apart. What stands on the parallels between the jaws is not over nothing.

  These limits are our own choice, on the careful side.
- *A drill goes as deep as this hole, and not as this part.* A hole through one wall stops 1 mm after the point of the
  drill is out of the wall. Without 1 mm more of air behind that, the hole is named under "Not on this page". A bore
  under a counterbore is blind when it has a floor. Two blind holes on one line are two holes. A depth that does not
  start at the top of the part says that it counts from there. A hole with nothing of the part under its end, out to
  its wall, is open, also when the file has no edge there (CamCraftLabs#1350). A hole a little narrower under it is a
  step, and the drill stops there.
- *Each end mill has its own limit of depth* (CamCraftLabs#1350). The first one is checked and printed with the outline
  and the wide places, the last one with the openings, slits and narrow places. A place is wide only when it is sure
  (CamCraftLabs#1412): a tool from above reaches the whole floor, the first end mill fits at each point where the width
  is measured, and no smaller corner stands on it. A part gets no steps when an end mill is too short for its places.
- *Metal that stays is said, and does not stop the page* (CamCraftLabs#1412). This is for a small corner of the outline
  that the last end mill is too short for: the part is safe to make, but it is not the part of the drawing.
- *A number only from a page that was opened*, in `data/machinability/worksheet.json`, each with its source:
  - End mills: RedLine Tools, *General Purpose Carbide Endmills Speeds & Feeds*, p. 216 (uncoated, the low end).
  - Drills, half speed for a first run, half feed in a deep hole, 0.6 of the feed without flood coolant: University of
    Florida, EML2322L *Drilling and Milling Speeds and Feeds*, sheets 2 to 5, 8 and 9; acetal from the Design Lab's page.
  - Depth in a slot: Haas Tooling, *Speeds and Feeds*: 1.0 x D for non-alloy steel and 0.5 x D for austenitic stainless
    steel (HTM 03-3136 to 03-3155, sheets 1 and 2), 0.5 x D for wrought aluminium (HM42 3FL, sheet 2) and 1.0 x D for
    brass (HSAM2 03-3063 to 03-3075, sheet 1). For aluminium the HSAM2 sheet allows 1.0 x D; the lower one is taken.
  - Bars: Alro *Metals Guide*, sections 1, 5 and 6. Anodizing: MIL-A-8625F, pp. 16 and 17.
- *Careful first values.* Half of the speed, and a quarter of the depth that the source allows. The printed page gives
  the quarter only and says not to go deeper, because the block is held by about 8 mm: the limit of the source is one of
  the tool, not of this hold. The limit is under the why.
- *What the sources do not say, the page does not say.* No depth for acetal (the Haas row for plastics names
  duroplastics, and acetal is none), no bar list for acetal and brass, no speed for a spot drill.
- *What protects a person is printed.* The whys are not on paper, so the run in the air, the emergency stop, the handle
  of the vise, "if it moves, do not start" and "never straight down" are in the lines, and the first ones stand before
  step 1.
- *The data format* is `machinability-worksheet/1`: `schema`, `file`, `material`, `ready`, `stock` and `sections`, each
  with `id`, `title` and `lines` (`step`, `text`, `why`, `source`, `rpm`, `feed_mm_min`). The ids of the sections are
  `other_way`, `material`, `start`, `setup`, `tools`, `watch`, `finish`, `check`, `unknown` and `fix_first`.
- *In the plugin* the page is made for at most 150 faces, because it rates the design in the same run.

**Why.** A person who has never made a part cannot choose between ten ways, and a page that is wrong once can cost a hand
or a machine. So the page is the same simple way each time, starts slowly, and gives nothing that it cannot show a source
for. The five example pages were read twice by an agent as a reviewer for dangerous steps and once by an agent as a
beginner. No machinist and no beginner in person has read them yet.

**Dropped.** The findings about the distance of a hole from an edge on this page: it is a rule about how strong a joint is,
and it read as an alarm on a sound part. A larger choice of materials: the list is short on purpose, and one row of the
table adds another. Tabs and double-sided tape as a hold: they need experience.

**Cost to change.** A material is one row in `worksheet.json` with its sources, and its texts in each language. A new field
in the JSON keeps the form's number; a changed or removed one raises it.
