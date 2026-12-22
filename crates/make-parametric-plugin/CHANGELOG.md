# Changelog

What changed for users of the Make Parametric SolidCraft plugin. Each release's section is also
the section of `CHANGELOG.md` in `mkinney/solidcraft-make-parametric`, which the release workflow
publishes as the release notes.

## [Unreleased]

## [0.2.0] - 2026-12-22

- New: **Tidy history** previews names and folders for a long row of steps, and **Apply tidy** makes the change. A step
  with a default name is named after its body ("Table, cut 3"), and each run of two or more steps of one body goes
  into a folder (a design with only one body gets no folder).
  Names and folders that you made stay, and nothing is reordered. One Undo takes it all back (CamCraftLabs#989).
- The preview also lists the steps that have a warning, with advice. The plugin does not repair them: at most it gives
  such a step a name and a folder, as it does for the others.
- Every body is measured before and after. If one changed, the whole change is taken back.
- One run reads the details of at most 230 steps (sketches, steps after the timeline marker, and
  linked or imported parts are not counted) and makes at most 230 changes. A larger design is refused, and the message gives its count.
- The update needs no new SolidCraft permission.

## [0.1.2] - 2026-12-20

- The Workshop listing gets its own page: what the plugin does, one captioned picture per step, and
  what it does not ask for. The plugin itself is unchanged.

## [0.1.1] - 2026-12-20

- The Workshop listing and the README now show the plugin's panel (Scan, rename, Apply).
  The plugin itself is unchanged.

## [0.1.0] - 2026-12-19

The first release.

- New: **Scan** lists every plain number in the open design's features and sketch dimensions,
  including the dimensions of 3D sketches, grouped by kind and value, with a proposed parameter
  name (`m6_clearance`, `hole_depth`, `fillet_radius`, `pocket_depth`, `plate_length`). Repeated
  numbers and the main sizes of the part are ticked.
- One scan reads the details of at most 105 sketches and extrudes together, the sketches first.
  An extrude past that budget is not read: its distance gets the plain name `extrude_distance`
  instead of `pocket_depth`, `boss_height` or `plate_thickness`, and is ticked only when the same
  number is used more than once.
- New: click a row to tick or untick it; double-click it (or press **Rename**) to change its name.
- New: **Apply** makes a parameter for each ticked group and sets every number of the group to it.
  One Undo takes it all back.
- One Apply makes at most 120 parameters, and stops before the group that would take it over 6,000
  numbers. A group is never split: when the first ticked group alone has more than 6,000 numbers,
  that Apply sets all of them and makes only that parameter. When groups are left, it says how
  many; they keep their ticks and the names that you gave them, and the next Apply makes them.
- If the list that **Scan** made is out of date (a number is new, gone, or has another value or
  proposed name), Apply refuses and asks you to scan again. This holds for a direct Apply too (an
  agent, a script). A change that leaves the list the same, such as a new mirror, does not stop it.
  The ticks and names that you changed are kept for the open design only: after you close and open
  it again, press **Scan** again (CamCraftLabs#799).
- A name has the letters `a` to `z` and `A` to `Z`, digits and `_`, does not start with a digit, has
  at most 64 characters, is not a unit, function or constant of SolidCraft (`mm`, `sin`, `pi`), and
  is not the name of another row or of a parameter that the design already has.
- The names `e` and `E`, and names that start with either and a digit (`e1`), are refused:
  SolidCraft reads `2e+1` and `2e1` as exponents, so such a parameter would not mean one thing
  (CamCraftLabs#751).
- A design with more than 10,000 plain numbers, or more than 20,000 features, is refused with the
  reason before anything is written. So is a tick or a name whose change would make the panel's
  record (the ticks and names you changed) larger than its 64 KiB (CamCraftLabs#798).
- What a scan cannot use is left out with its reason, and the rest goes on: a feature with no
  numeric input (a mirror, a loft), a sketch with no dimension yet, a sketch that is rolled back, a
  feature that already fails, an input that is already an expression, a driven dimension, a zero,
  and the dimensions of each sketch after the first 105 (one scan reads at most 105 sketches).
  The scan reply (for agents and scripts) lists them under `skipped`, at most 500 one by one, and
  counts all of them by reason in `skipped_counts`. Each group also says its `quantity` (length,
  angle or count).
- Needs SolidCraft 0.67.0 or later. Asks for no permission: no files, no network. It reads
  SolidCraft's design token (`design@0.1`) only to know which design is open, and runs within
  SolidCraft's own limits for a plugin, so the install screen has nothing to approve.
- The plugin's texts are translated into 23 languages: Arabic, Bulgarian, Czech, Danish, Dutch,
  Finnish, French, German, Hindi, Hungarian, Italian, Japanese, Korean, Norwegian (Bokmål), Polish,
  Portuguese, Romanian, Russian, Simplified Chinese, Spanish, Swedish, Turkish and Ukrainian. No
  native speaker has reviewed any of them; corrections are welcome. This release always shows
  English: SolidCraft does not yet tell a plugin which language you use. The translations show only
  in a later release of the plugin, made once SolidCraft's plugin API names your language.
- Known limit, from SolidCraft (CamCraftLabs#803): a sketch dimension that follows a parameter may
  move at both ends when the parameter changes, where a number typed into the dimension keeps its
  first point. So after Apply, a change can place a sketch a little differently than typing the
  number would. In two of SolidCraft's own example designs, a feature that broke at 10% more kept
  failing when the parameter was set back, where typing the first number back repaired it.
- CI checks 30 SolidCraft feature kinds and two worked examples (a bracket and a turned knob): each
  is scanned, made parametric, changed, and must measure like the part drawn with the new numbers
  (CamCraftLabs#742). It also runs the plugin on SolidCraft's own example designs: each new
  parameter is changed and set back, and compared with the same numbers typed by hand
  (CamCraftLabs#780).
