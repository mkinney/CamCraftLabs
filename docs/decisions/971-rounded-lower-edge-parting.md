---
issue: 971
summary: "mold check: the default parting plane rises to the top of a lower-edge rounding when that is the only thing under the first vertical wall (and says so); a face on the parting plane within the model's tolerance is not an undercut; a per cent undercut in the thousands never reaches the user; the 0.00 mm side-hole wall of the issue is a real knife edge"
---

## CamCraftLabs#971 - the rounded lower edge, the keychain, and the 0.00 mm wall

**Decided.**

- **The default parting plane rises over an edge rounding (option 1 of the issue).** When
  `--parting` is not given and the first vertical wall of the part does not reach its lowest
  point, the check reads the faces held at the default plane: when every one of them under that
  wall is of an edge rounding or chamfer (below) and whole under the wall, the plane goes to the
  top of those faces and the check reports
  it (`parting_raised` in the JSON, a note in the text report, a row of the shop report, a paragraph
  on the report page, the same note in the summary of the Moldability plugin and of the web page): the
  height it had, the height it has, and the faces. The check runs at the new height and reports
  whatever still holds, so a side hole above the rounding stays found. A flat-bottomed part with a
  sharp edge (a face running along the pull reaches the bottom) keeps the lowest point.
- **What an edge rounding or chamfer is.** It is not a hole wall, not horizontal (0.06 degree) and
  not a drafted wall: a plane or a cone within 15 degrees of the pull is a wall, and so is a curved
  face that stands on the bottom and leans no more than that. The 15 degrees are our own choice,
  between the draft of a molded wall and a usual chamfer. A rounding may be several faces one above
  the other, so joined faces are judged together: they must stand on the part's lowest point, and a
  face next to them must rise above them. Without these two tests a sharp-edged box with 3 degrees
  of draft had its plane raised to its very top, which hid a real undercut
  (`crates/mold/tests/parting_edges_971.rs`).
- **A face on the parting plane within the model's tolerance is not held.** `step_to_json.py`
  now emits each face's own geometric tolerance (`BRep_Tool.Tolerance_s`), `Face` carries it, and
  the held test does not hold a sample that lies within `max(tolerance, 1e-6 mm)` of the parting
  plane. This is the keychain's fix: its faces sit a hair off the plane the owner named. For its
  draft such a sample leaves to the side it faces: a face flush with the plane is shaped by the
  half in front of it, and read as -90 degrees of draft before.
- **On a curved face the surface through the triangle's corners decides, not the chord alone.**
  A coarse mesh chord can lean against the way out while the true surface is drafted (the
  keychain's letter walls read -0.03 against a true +0.05). A sample is held at once when its
  mesh triangle leans against the way out and one of these agrees: the face's own normal from the
  model, or, on a curved face, the mean of the normals at the triangle's corners (each the mean of
  the face's triangles around it). The face's normal is that of one point only, so on a curved
  face it can confirm a lean but never rule one out. On a plane it is exact and does rule it out.
- **A ray hit on the sample's own face is judged by the same test.** The hit holds when the
  triangle it meets leans against the way out by that test, at any distance, or when it is at
  least a sample spacing away. Here a lean over 0.06 degree counts, the limit under which a face
  runs along the way out: with the 1 degree of the held-at-once test, a wall with up to 1.15
  degrees of reverse draft was only a draft note. A distance alone does not tell mesh noise from
  a small real hook: a ball of 0.2 mm radius over the parting plane lies whole inside one spacing
  and is an undercut (`crates/mold/tests/small_hook_971.rs`). A face that runs along the way out never holds itself.
- **The ray reads only the front of another face.** A hit on another face blocks only when that
  face points against the way out: a hit from the back side is a ray that starts inside a mesh
  chord, and is stepped past (the letter tops of the keychain were clipped by rays from behind).
- **A per cent undercut of 1000 % or more never reaches the user.** The bound holds for the
  number as shown, with two decimals (999.996 % counts as 1000 %). Such a value grows only when
  the sample sits near the part's axis and the freeing move would run almost to it, so it is not
  a measure: the finding then says no sideways move frees it. The keychain's 2877 % and 3481 %
  were this artifact.
- **Injection only.** `mold cast`, `mold rotational` and `mold rubber` keep their own parting
  choice; the raise belongs to the injection default.
- **The 0.00 mm wall of the issue is a real knife edge, not a measure-at-an-edge artifact.** With
  a side hole low enough to cut into the bottom rounding, the material between the hole and the
  rounding genuinely tapers to zero there; a clean rim, or one merely tangent to the rounding,
  measures the wall true. `MOLD-WALL` reports the will-fail wall, and no code changed.

**Why.** The issue's first case: a box with an R2 lower edge read "cannot be made" because the
rounding curves inward under the default plane; a person puts the parting line at the top of the
rounding, so the default should. The second case (the public keychain, really molded on a hand
press) showed the two geometry artifacts above; the tolerance and back-side rules remove all
undercut findings there, which the test holds. The synthetic parts are in
`data/mold/test-parts/` (`rounded_box`, `rounded_box_hole`, `cup966`, `tray971_low`), built by
the scripts in `tools/mold-parts/`; the keychain brep comes from the public model at
https://raw.githubusercontent.com/mkinney/solidcraft-mold/ec544824290ffd13d04383f96916237e9fee2709/examples/keychain/keychain-mold.step
(the STEP itself is too large to store; provenance is in `crates/mold/tests/rounded_971.rs`).
No CAM output was read or copied.

**Dropped.** Option 2 (keep the plane, downgrade the finding to "move the parting line up to
Z = ..."): the issue allows either, but the raise makes the part check out clean on the parts a
person would actually mold, and the note still says what moved. A tolerance read from the mesh
chords instead of the face: the STEP face carries its own tolerance, and the mesh has none.
Lowering or raising the parting line for the casting, rotational and rubber processes: out of
scope, they keep their own defaults.

**Cost to change.** The raise is one module (`crates/mold/src/parting.rs`) behind one call in
`check.rs`: dropping it back to "always the lowest point" removes the call and the note. The
sanity bound is one constant (`PCT_SANITY`) in `undercut_find.rs`. The tolerance field on `Face`
is additive (`#[serde(default)]`), so old reader output still reads.
