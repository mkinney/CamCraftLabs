# Calling Moldability from another tool

Moldability's `check` and `fix-draft` entries may be called by other plugins or
SolidCraft scripts. This contract starts with
0.3.4 (CamCraftLabs#984); 0.3.3 and older have no `schema`. Reject absent or unsupported
schema numbers. Schema **1** applies to the entry result, inside SolidCraft's
`result` envelope. It versions the reply, independently of the plugin version.

## Check

| Field | Type and meaning |
| --- | --- |
| `schema` | integer, 1 |
| `rating.verdict` | `ready`, `costly`, or `cannot_be_made` |
| `rating.score` | integer 0–100, or null for `cannot_be_made` |
| `rating.text` | display string; never parse it |
| `finding_count` | integer, length of `findings` |
| `findings` | array of the records below |
| `open` | array of strings, in the language of the panel: each part of the check that could not run or could not judge, as a whole sentence. Empty when the check is whole. With a sentence here the panel says "Not ready: check incomplete" in place of "Ready to make" or "Can be made, but costly"; a finding that must be fixed is still said first. `rating.verdict` does not change with it: the verdict counts the findings alone. Never parse the sentences; test whether the array is empty |

`cannot_be_made` means an unsafe or will-fail finding exists under the selected
process, material and settings. `ready` is the check's result, not a guarantee
of safe tooling or a manufactured part. A normal panel refusal instead returns
`schema: 1`, `checked: false`, `error` and `what_to_do` strings, with no rating.
Host failures return a command error, not a schema reply.

`check` reads each body where it stands in the design, also in a component that is moved or
turned (CamCraftLabs#1382). Up to 0.3.10 the findings of a part in a moved component were at its
place before the move. A part that is placed more than once is checked one time, under its own name:
`bodies_left_out`, an array of body names, has its copies, and is empty when there are none.

Each finding has:

| Field | Type and meaning |
| --- | --- |
| `rule_id` | stable rule identifier string |
| `severity` | `unsafe`, `will_fail`, `costly`, or `note` |
| `what` | display string describing the problem |
| `where` | display string or null |
| `at` | three numbers in mm in the design frame, or null |
| `faces` | array of matched SolidCraft face-name strings; may be empty |
| `row` | opaque panel selection id string or null; valid for this check only |
| `measured`, `limit` | strings with units, or null; display values, not numeric APIs |
| `fix` | first suggested advice string, or null |

Other check fields (settings, counts, hints, hinges) remain available but are
outside this contract. Consumers ignore unknown fields. Display wording may
change with catalogs; branch on identifiers and enums instead.

## Check a part for another plugin

A plugin cannot call `check`: SolidCraft 0.68.0 runs `plugin.run` without any
folder, so the STEP export fails there. Call `check-part` (CamCraftLabs#1228). It
reads the part from SolidCraft's own lists, writes no file, keeps no settings,
shows no panel and changes nothing. All parameters are optional:

| Parameter | Type and meaning |
| --- | --- |
| `process`, `material`, `pull`, `side_actions` | strings, as `check` takes them |
| `parting` | number: the coordinate of the parting plane along the pull in mm, below 0 too; left out: the default plane |
| `bodies` | array of body names; left out: all bodies, checked together |

The reply is the one above, worst findings first, with at most 100 findings and
50 face names each, `row` null and `hints` empty. It has four more fields:

| Field | Type and meaning |
| --- | --- |
| `checked` | boolean; false for a refusal, which has `error` and `what_to_do` |
| `findings_left_out` | integer: findings over those limits, less serious than the ones given |
| `draft_used` | `outside_deg` and `inside_deg`, the draft asked for with this material; null for a process other than injection |
| `bodies_left_out` | array of body names left out of the check: the copies of a component; empty when none was left out |

Refused this way: bad parameters, a body that is not there, a mesh body, a part
whose mesh does not fit its faces, a part in a moved or turned component, and a part
that is estimated to be too fine for SolidCraft's mesh limit. Of a component placed
more than once, the first placement counts for a body under its own name (`Block`).
A copy (`Block (Part:2)`) is never asked for: SolidCraft has no mesh of a copy, and
the failed call ends the caller's run (CamCraftLabs#1382). With `bodies` naming a copy,
the reply is a normal refusal that says to ask for the part under its own name; without
`bodies`, the copies are left out, the rest is checked, and the reply names the copies
under `bodies_left_out`. Up to 0.3.9
a part in a moved or turned component could come back as `checked: true` with the
part in the wrong place (CamCraftLabs#1321): with those versions, call `check-part`
only for a part whose component is not moved or turned.

The caller needs the `plugin` command group, `named: true`, and `path` as the full path of
Moldability's own folder. Moldability needs its memory approved, and no folder.
The findings can differ a little from those of `check`, which reads the exact
STEP file. The differences on the mold test parts, measured on the released 0.3.8:
[moldability-plugin.md](../moldability-plugin.md#check-part-the-check-another-plugin-calls).

### A part for a silicone mold

With `process` `resin-silicone` (CamCraftLabs#961), `check-part` also takes the fields of a
silicone mold as the dialog has them, all optional: `silicone`, `backing` (ids of the material
table, such as `dragon-skin-20-nv` or `bbdino-super-elastic`), `silicone_viscosity`,
`silicone_pot_life`, `silicone_density`, `label_weight`, `label_volume`, `elongation`, `modulus`,
`backing_elongation`, `cast_viscosity`, `cast_pot_life`, `cast_density`, `silicone_over`,
`pressure`, `vacuum`, `vacuum_time`, `room`, `box_height` (numbers; 0 is "not given") and
`vacuum_in_box`, `vibration`, `off_board`, `all_directions`, `silicone_filled` (true
or false), `fill_up` (`turned`, `same`, or a direction as `pull` takes it), and
`box_length`, `box_width` (numbers). `pull` is the way the
mold lifts off the master, up while the silicone is poured. `fill_up` is the way up while the
mold is filled, chosen apart from it; left out, the mold is turned over. `material` is what is cast.

The findings are RESIN-AIR and RESIN-STRETCH. The reply also has `silicone`:

| Field | Type and meaning |
| --- | --- |
| `silicone.height_mm`, `silicone.over_mm` | numbers: the part along the pull, and the silicone over it |
| `silicone.pockets`, `silicone.air_cm3` | two numbers each: the silicone pour, then the casting |
| `silicone.level_roof_cm2` | two numbers: level roof under which bubbles can stay |
| `silicone.board_cm3` | number: space under the master that the board closes |
| `silicone.closed_cm3` | two numbers: space that the silicone cannot reach at all (a closed void), then space that what is cast cannot reach (a body that is not joined to the opening). Over 0 the panel says "Not ready: check incomplete" |
| `silicone.small_pockets` | number: high points of both pours with a pocket too low or too narrow to measure. Over 0 the panel says "Not ready: check incomplete" |
| `silicone.stretch_measured`, `silicone.most_stretch_pct` | whether the stretch round the outside could be measured, and the most. When it could not, the panel says "Not ready: check incomplete" |
| `silicone.stretch_held` | number: faces in a hole, a pocket or a hollow that hold the silicone, where the stretch is not measured. With `off_board` also in a pocket from below that is wider inside than its mouth. Over 0 the panel says "Not ready: check incomplete" |
| `silicone.stretch_open` | null when the stretch was compared with an elongation at break that holds, or when there is no undercut; `"unknown"` when a layer has no elongation at break; `"fresh"` when the silicone carries filler and only the fresh silicone's value is known for a layer. With either word the panel says "Not ready: check incomplete" |
| `silicone.silicone`, `silicone.cast` | each: `name`, `viscosity_cp`, `pot_life_min`, `density_g_cm3` (number or null), `sources`, `missing` (of `viscosity`, `pot_life`, `density`), `depth_mm`, and `estimate` (`stays_under_mm`, `leaves_over_mm`, `gap_mm`) or null. `cast` is null for a filled mix |
| `silicone.filled` | true when what is cast is a filled mix: the checks of the shape only |
| `silicone.backing` | as `silicone.silicone`, for the backing's own pour; null without a backing of the table |
| `silicone.vents` | array, one for each pocket of trapped air: `pour` (`silicone` or `cast`), `at` (three numbers in mm: the highest point of the pocket, where a vent lets its air out), `faces` (face ids), `height_mm`, `volume_cm3` |
| `silicone.silicone_up`, `silicone.fill_up` | three numbers each: up while the silicone is poured, and up while the mold is filled |
| `silicone.directions` | empty unless `all_directions` was true; else six records, one for each axis: `up` (three numbers), `label` (`+Z`), `pockets` and `air_cm3` (two numbers each: the silicone poured with that axis up, then the mold filled with that axis up; the two do not depend on each other) and `board_cm3` |
| `silicone.narrow_gap` | null when no such space was found; else `mm` (the middle one of the shortest rays of a place that agree), `faces` (the ids of the faces that most of those rays start on or meet, at most six), `at` and `round` (true for a round hole: its rays run across the inside of a cylinder; the ring between a pin and its bore is not round): the narrowest slot, hole or pocket of the part, or space between two of its bodies, which the silicone must run into. A round hole is held against 1.63 times the gap that the silicone fills, so the number in its line is that much larger than the gap in the lines of the silicone. A closed void is left out, and so is what lies under the part and over the board when the board closes a space; a hole that is open at the top is kept. A straight pin in a bore on the same axis and of the same radius (within a thousandth of a millimetre and the tolerances of the two faces), or a little larger as in a press fit, is a joint that touches: what the flats of the two meshes leave between them is left out. A pin that is smaller than its bore leaves a ring, and `mm` is then the difference of the two radii, not a ray. Only cylinders are known in this way: a cone in its socket or a ball in its cup that touches can still give a sliver. It is the narrowest that was found, not a proof: the samples lie as far apart as for the wall, finer on small faces (about six thousand finer samples in all, so a part with more than about two thousand small faces gets none), `mm` can be up to a quarter above the shortest of the rays that agree, a space that gets fewer than three rays is not seen, nor one whose walls stand more than about 45 degrees from facing each other. For a part that was read as one surface, `faces` has the number of each body, `[0]` for one body |
| `silicone.thin_wall` | null for a part with no wall; else `mm`, `faces` (face ids) and `at`: the thinnest wall, as the part check measures a wall |
| `silicone.amounts` | `part_cm3`; `cast_g`, `silicone_cm3` and `silicone_g`, each a number or null (the weight needs a density, the silicone needs `box_length` and `box_width`). `silicone_g` is also null for a silicone that carries filler and for a mold of two layers, whose split is not known |
| `silicone.lines` | display strings; never parse them |

## Check a silicone mold for another plugin

`check-mold` (CamCraftLabs#961) measures a silicone mold as it is built in the design. Like
`check-part` it writes no file, keeps no settings, shows no panel and changes nothing.

| Parameter | Type and meaning |
| --- | --- |
| `master` | string, needed: the body of the master (the part as it is molded, scaled for shrinkage) |
| `silicone` | array of body names: one piece, two halves, or a face coat and its backing |
| `inserts` | array of body names: rigid inserts inside the silicone |
| `shell` | array of body names: the halves of the rigid shell, in the order in which they come off |
| `shell_pulls` | array of directions, one for each half (`+y`, `-z`, `x,y,z`); left out: the best of the axes for each |
| `part`, `shrink` | together: the body of the part as it should come out, and the shrinkage of the casting and the silicone in per cent (below 0: the material grows) |

The reply has `schema`, `checked: true`, `rating`, `finding_count` and `findings` as above (each
finding with `rule_id`, `severity`, `what`, `where`, `measured`, `limit`, `fix`, and `body`, the
name of its body; no `faces` and no `row`). The rules are RESIN-INSERT, RESIN-SCALE and
RESIN-SHELL. It also has:

| Field | Type and meaning |
| --- | --- |
| `silicone` | array, one for each silicone body: `name`, `cavity_pct`, `cavity` and `openings` (face ids of that body), `thinnest` and `to_opening` (each `mm`, `from`, `to`, `from_face`, `to_face`, or null) |
| `inserts` | array: `name`, `cover` (`silicone`, `within`, `touches`, `no_silicone` or `unknown`), `nearest` |
| `scale` | null without `part`; else `by_volume`, `along_xyz`, `shrink_pct`, `asked`, `volume_exact` (false here: the volumes are of meshes), `volume_off` |
| `shell` | null without `shell`; else an array, one for each half: `name`, `pull`, `chosen`, `contact_mm2`, the share and the faces with no draft, and what stands in its way |

No limit is applied to the thinnest silicone: no source gives one. What is refused (a body that
the design does not have, a copy, a body in a moved component, a mesh that is not closed) is
`checked: false` with `error` and `what_to_do`. The entry is new in the build after 0.4.0.
SolidCraft headless runs it on a made-up mold in the plugin's own test cases; it has not been
called from another plugin yet.

## Fix draft

A normally refused fix returns `schema: 1`, `applied: false`, and `status`
(string). No geometry change is retained. A successful fix returns:

| Field | Type and meaning |
| --- | --- |
| `schema`, `applied` | integer 1, boolean true |
| `status` | display string |
| `findings_fixed`, `findings_skipped` | arrays of 1-based finding numbers from the pre-fix check |
| `radius` | fillet radius in mm or null (draft has no radius) |
| `outside_radii` | array of radii in mm (empty for draft) |
| `left_of_this_kind` | nonnegative integer, remaining findings of the selected fix kind |
| `check` | the schema-1 check of the changed design |

This contract also covers `fix-corners`. No automatic fix implies approval of
the whole design. Command failure aborts the host transaction.

## Example caller

Run from this checkout with an installed plugin and an existing design:

```sh
python3 tools/moldability-caller/check.py --plugins /path/to/plugins part.sc
```

It prints the `will_fail` finding records as JSON. Missing, disabled or
unapproved Moldability produces an actionable error and exit 2 without calling
it. It never installs plugins or grants permissions. Discovery uses
`plugin.list`, then `plugin.grants` and named `plugin.tools`; the current package
hash must match the stored approval, with the file group and STEP folder read
and write granted. The named `moldability.check` command passes that verified
approval hash in `approval` and its entry inputs in `params`.
Existing approvals are retained with `--keep-plugin-approvals`. Review and
approve installation separately. A changed package must be approved again.

The example follows SolidCraft v0.68.0's `crates/engine/src/schema/plugin.rs`,
`crates/engine/src/cmd/plugin.rs` and `crates/craft-plugin/src/lib.rs`
(Apache-2.0). On that version a failed command ends a calling plugin's run;
catching a refused `plugin.run` is not a discovery strategy. A plugin caller
also needs the host's plugin command group and declared commands.

## Compatibility changes

`tests/reply_schema.rs` pins schema 1, field names, types and source-value
mapping, including fix/refusal construction shared with the Wasm entry.
Changing a required field's name, type or meaning requires a new schema number,
an updated contract test and documentation, and a changelog fragment describing
the break. Adding optional fields keeps the number. Callers reject unknown
schemas until they implement them.
