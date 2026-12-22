---
issue: 971
summary: "mold check: the default parting plane rises to the top of a lower-edge rounding when that is the only thing under the first vertical wall (and says so); a face on the parting plane within the model's tolerance is not an undercut; a per cent undercut in the thousands never reaches the user; the 0.00 mm side-hole wall of the issue is a real knife edge"
---

## CamCraftLabs#971 - the rounded lower edge, the keychain, and the 0.00 mm wall

**Decided.**

- **The default parting plane rises over an edge rounding (option 1 of the issue).** When
  `--parting` is not given and the first vertical wall of the part does not reach its lowest
  point, the check reads the faces held at the default plane: when every one of them is an edge
  rounding or chamfer (a curved face that is not a hole wall, or a leaning plane), whole under
  the wall and touching the bottom, the plane goes to the top of those faces and the check reports
  it (`parting_raised` in the JSON, a note in the text report, a paragraph on the page): the
  height it had, the height it has, and the faces. The check runs at the new height and reports
  whatever still holds, so a side hole above the rounding stays found. A flat-bottomed part with a
  sharp edge (a face running along the pull reaches the bottom) keeps the lowest point.
- **A face on the parting plane within the model's tolerance is not held.** `step_to_json.py`
  now emits each face's own geometric tolerance (`BRep_Tool.Tolerance_s`), `Face` carries it, and
  the held test does not hold a sample that lies within `max(tolerance, 1e-6 mm)` of the parting
  plane. This is the keychain's fix: its faces sit a hair off the plane the owner named.
- **The facing test asks both normals, and the ray reads only the front.** A sample is held at
  once only when both the local mesh triangle's normal and the face's own normal from the model
  lean against the way out: a coarse mesh chord can lean the wrong way while the true surface is
  drafted (the keychain's letter walls read -0.03 against a true +0.05), and a face normal of a
  big round can lean against the pull while the surface at the sample does not. A hit on another
  face blocks only when that face's normal points against the way out: a hit from the back side
  (normal along the pull) is mesh-chord noise and is stepped past. This is the second keychain
  fix: the letter tops were clipped by rays from behind.
- **The held geometry's own face does not hold itself.** A ray hit on the sample's own face is
  stepped past while the walk is under the sample spacing; a hit at or beyond the spacing holds
  the sample (a face that curves back over itself really does hold).
- **A per cent undercut of 1000 % or more never reaches the user.** Such a value grows only when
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
