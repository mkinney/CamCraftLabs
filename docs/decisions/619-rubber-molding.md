## CamCraftLabs#619 - Molded rubber as a process of the mold check

**Decided.** A new process row `rubber` in `data/mold/processes.json`, one generic rubber
(`rubber`, a new row kind `elastomer` in `materials.json`) and a hardness input (Shore A:
`mold check --hardness`, the MCP argument `hardness`, the plugin dialog field and the page
option). Seven new rules in `data/mold/rules.json`, all from one new source, Minnesota Rubber and
Plastics, Elastomers and Thermoplastics Engineering Design Guide (2011), at the pages that the
issue gives:

- RUBBER-KNIFE-EDGE (will fail, p. 2-5): an edge where two faces meet in a wedge under 60 deg
  (our own reading: the guide names no angle), or such a wedge that ends in a flat narrower than
  0.25 mm (0.010 in). A flat of exactly 0.25 mm passes.
- RUBBER-HOLE (costly, p. 2-5): a round hole deeper than 2 x its diameter, or narrower than 1.27
  mm (about 0.050 in). Blind or through, along the pull or across it.
- RUBBER-CORNER (p. 2-4): a corner seen from the top, that is a sharp edge or a round that runs
  along the pull (a round up to 100 deg; a post or boss is not a corner). Under 0.25 mm costly,
  from 0.25 to 1.27 mm a note, 1.27 mm and over is better and passes.
- RUBBER-PARTING-EDGE (costly, p. 2-4): a convex round (up to 100 deg) on an edge that lies on the
  parting plane; the guide says to keep it square and gives no radius, so any round is reported.
- RUBBER-UNDERCUT (costly, p. 2-4): the undercut of the injection check (the same measure), but
  costly and not "will fail", with the measured per cent and the limit
  "no limit cited (OPEN-RUBBER-UNDERCUT)". New open question `OPEN-RUBBER-UNDERCUT`: the guide
  gives no per cent undercut that a rubber strips off. The check cites no limit until a source
  gives one.
- RUBBER-HARDNESS (note, p. 2-4): a hardness given outside 30-80 Shore A, when the part has an
  undercut. No hardness given, or no undercut: no note.
- RUBBER-INSERT (p. 2-6, rubber over an insert at least 0.51 mm): a rule of the table only; the
  part check does not find inserts.

No MOLD-RIB, MOLD-BOSS, MOLD-WALL, draft or gate rule is listed for the process: the guide does
not support them for rubber. The check gives no hints and no nominal wall. A side action or a
texture is refused with a reason (rubber stretches off the core; the guide has no texture rule).
`mold make`, `mold::make::make` and the plugin's **Make mold** refuse the process with one message
(`mold::rubber::MAKE_REFUSED`).

**Why.** A grommet or a lip seal was judged by rigid-plastic rules: its undercut "will fail"
although soft rubber stretches off the core, and its knife edge, which tears, had no finding. The
new process fixes both and adds the guide's other rules. The undercut is a cost because the guide
shows no per cent limit, and a made-up limit would be a silent wrong answer; the measure is shown
and the open question says what is missing.

**Rule ids.** `RUBBER-*` follows the other process rules (`CAST-*` for casting, `RESIN-*` and
`EPOXY-*` for those processes, `ROTO-*` for CamCraftLabs#618) and keeps the rubber rules apart from
the `MOLD-*` rules of injection, whose limits are for plastics. RUBBER-UNDERCUT is its own rule,
not MOLD-UNDERCUT, because its severity, limit and text differ.

**Our own numbers.** The 60 deg wedge of a knife edge (the guide names the flat, not the angle);
the 100 deg limit on a round that counts as a corner or an edge radius; that any round on the
parting line is reported; the note level between 0.25 and 1.27 mm of corner radius (the guide's
"possible" and "better"). Each is said in the rule's text or here.

**Sources.** The pages (2-4, 2-5, 2-6) are those that the issue gives; this change did not re-read
the guide. The rules are marked `source_checked` on the issue's citation, as the source check of
the table requires for a book; a reviewer with the guide should confirm the pages. The facts are
in our own words; the year (2011) is in the source line. The table note of `rules.json` says that
these pages were not re-read.

**Tests.** `crates/mold/tests/rubber.rs`, with five test parts made by
`tools/mold-parts/make_parts_rubber.py` (`data/mold/test-parts/rubber_*`): a lip seal whose lip
runs out to 0 mm gives RUBBER-KNIFE-EDGE, the same lip with a 0.25 mm flat gives none, one with a
0.10 mm flat gives one; a grommet with a hole D2 x 8 (4 x the diameter) gives RUBBER-HOLE, D4 x 8
(2 x) gives no finding at all, D1 gives the narrow-hole finding. The undercut test part gives
costly RUBBER-UNDERCUT with the measure and no limit, and the hardness note follows the 30-80
range. The parting-line round has a unit test on a hand-made round. The plugin and the page have
tests for the process, the field and the refusals.

**Dropped.** MOLD-RIB, MOLD-BOSS and the gate rules for rubber (no support in the guide). A
strip limit by hardness (no source). A hardness note without an undercut (the guide ties the
hardness limits to complex shapes and deep undercuts). A check of rubber over an insert (no insert
model yet). Sketches for the rule cards (the card shows the finding with no sketch; the sketches
of `data/mold/pictures/` are for the injection and casting rules).

**Cost to change.** The limits are numbers in `rules.json` (`flat_min_mm`, `wedge_max_deg`,
`depth_ratio`, `dia_min_mm`, `radius_min_mm`, `radius_better_mm`, `shore_min`, `shore_max`). When
a source gives a strippable undercut, `OPEN-RUBBER-UNDERCUT` closes and the undercut rule reads a
limit. Another rubber is a row of `materials.json` added to the process's `materials`.
