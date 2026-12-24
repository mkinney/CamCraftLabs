---
issue: 1085
summary: "Show jaws draws one suggested pair (plain, step or V) from a panel button and an entry with optional setup and jaws fields; the Fixture bodies are excluded from the rating, Moldability and Make Parametric"
---

## CamCraftLabs#1085 - a button that shows the vise jaws round the part

**Decided.** One **Show jaws** button at the top of the panel, and the entry `show-jaws` with
two optional fields, `setup` (a setup's side) and `jaws` (`plain`, `step` or `v`): without them
the first way to hold that is a pair of jaws suggests the setup and the kind. The jaws are drawn
by the plugin as parametric bodies - a blank box per jaw, cut cylinders for the relief grooves,
two boxes trimmed against a wedge for the V - sized from `data/machinability/jaws-4in.json` (the
owner's 4 in jaws, measured from the models in mkinney/cam-tools-and-fixtures the issue links),
placed by turning and moving the blanks about the part, and coloured steel grey and half
transparent. They are named `Fixture: ...`; the whole drawing is one SolidCraft run, so one
**Undo** takes them away, and a second press removes the old bodies first and draws again, also
as one step. The jaws may not cut the part: every triangle of the part's surface is cut to the material of
each jaw (within 0.002 mm, which counts as touching), and the call refuses with the reason (no pair
of faces, a pair wider than the vise, a grip below the settings, not round stock for the V, a bar
too thin or too thick for it, a part narrower than the step, an overlap with its depth and the number
of faces) instead of drawing.
The status line says the grip in height and length and the faces the jaws cover. Nothing counts
the bodies: the rating exports the part alone (`file.export` with the part bodies), the rating
fingerprint skips them, Moldability exports the part alone, and Make Parametric's scan and skip
list leave every `Fixture:` feature out.

**Where they sit.** The jaws close on the pair of faces, or the round stock, that the ways to hold
name, with the same later setups left out. Plain jaws, and V jaws on a standing bar, end level with the
top of what they hold (the part on parallels): jaws above a low part would show the tool blocked where
it is not. A part higher than the jaws stands on the bed. The grip in the status line is what the jaws
touch, not the size of the part. A bar larger than the groove takes touches the two edges of the V, and
the jaw is drawn there; a lying bar over 69.9 mm would reach below the jaws, and a bar under 10.5 mm
standing or 5.3 mm lying lets the jaws meet, so these are refused.

**Whose bodies.** A press takes away only the bodies with the names of the three jaws. Any other
`Fixture: ...` body is the user's and stays, but is left out of the ratings like the jaws.

**Translated.** The texts live in `locales/` (CamCraftLabs#1106) in every language. The `Fixture:` namespace stays English in every language - `jaws.prefix` (`Fixture: `) and the body names `jaws.fixed`, `jaws.movable` and `jaws.v` - because the rating, Moldability and Make Parametric leave the bodies out with `jaws::prefix()`, and a translated prefix would stop matching once the design is rated in another language (`crates/machinability/tests/jaws_names.rs` holds them). The other `jaws.*` feature names (the blank, the cuts, the V wedge, the colour and remove-old steps) and every plugin text are translated, keeping the `Fixture:` marker on the colour and remove-old steps, the typed values (`plain`, `step`, `v`, `top`, `right`), the placeholders and the file name `jaws-4in.json`. Shop terms follow `data/glossary` and `scripts/plugin-text/words`; none is reviewed by a native speaker yet.

**Why.** The issue wants to see whether the tool gets everywhere and what is in the way, at the
right size and place, without touching the part. The plan (#1084) already names the faces and
the ways to hold, so the button only has to pick and place; the geometry comes from the
host's own parametric commands, so no mesh or STEP is imported and the bodies stay editable.
The sizes are the owner's own vise (the issue links its models), written down as one data file
in our own words and numbers. Refusing instead of cutting follows the issue's rule: the part is
not changed, ever.

**Dropped.** A **Show it** button next to each way to hold (the issue's first sentence): the
panel's hold-way rows are text rows of the rating table, and SolidCraft 0.60.2's panel gives a
plugin no per-row buttons - only fixed-position buttons - so a per-way button cannot exist
until the host does; the `setup` field of the entry offers the same choice to scripts and
agents, and the owner is asked whether one top button plus the fields is enough (flagged in
the fix comment). Soft jaws cut to the outline, a plate with clamps, grip stock and a fixture
export: the issue puts each in its own issue. Importing the jaws' STEP models instead of
drawing them: the models are meshes of the owner's vise brand, and parametric blanks keep the
drawing inside the plugin's own commands and sizes. Clamping and plate ways: not jaws.

**Cost to change.** A per-way button later needs SolidCraft to give a panel a clickable row;
the entry's `setup` and `jaws` fields then stay as they are and the button passes them. More
vise sizes are rows of `jaws-4in.json`'s shape plus a setting like `vise_width`. Another jaw
kind is a `JawType`, a text id and its cuts in `jaws_script.rs`.
