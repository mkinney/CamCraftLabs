---
issue: 615
summary: "MOLD-SNAP and MOLD-SNAP-ROOT for picked straight snap-fit arms: strain against the plastic's limit (Ticona p. 67, Bayer p. 86); the arm's thickness against the wall measured beside it (costly over 2/3, a note from 1/2, or when MOLD-RIB already reports it) and a note for a root radius under 0.38 mm (Bayer p. 87 from the issue, page not yet checked); a tapered arm is refused"
---

## CamCraftLabs#615 - MOLD-SNAP: the bending strain of a picked snap-fit arm

**Decided.** A mold check takes picked snap-fit arms as a new input, the same in every consumer:

- CLI `mold check --snap F3,F4,F5` (once for each arm, or `F3,F4;F9,F10`), MCP `check_part`
  property `snap_arms` (a text, or a list of texts), the plugin's `check` dialog field
  `snap_arms` (a text). One arm is the list of its face ids. The default is no arm (empty text,
  empty list, or the property left out), so a check without it gives the same findings as before.
- `MOLD-SNAP` gives the strain of a straight arm, `3 x Y x h / (2 x L^2)` (Ticona TDM-1 p. 67,
  Fig. 9.01), against the short-term limit of the plastic for one assembly, and 60 % of that for
  repeated use (Bayer, Part and Mold Design p. 86, Table 4-1). Over the limit for one assembly:
  will fail. Over 60 % of it: a note, "for one assembly only". A plastic with no cited limit:
  a note that shows the strain and no limit.

**Method (our own).** The check measures the arm from its picked faces.

- The arm bends across its broadest flat faces (the plane direction with the most picked area).
  Its length runs along the other plane direction in which the picked faces reach furthest.
- The outline that L runs along comes from the **side faces** only: the plane faces across both
  of those directions.
  A broad face that goes on into the wall does not change L (review of #652, B4).
- **h** is the gap between the thinnest pair of picked broad faces that face away from each
  other and cover a common part of the length (the arm, not the hook's top or a groove under
  the hook). The thickness of the end of the outline is not used: a
  root fillet or a ramp hook changes it (review of #652, BLOCKER).
- **The hook** is a picked face across the length that stands fully outside the arm's
  thickness (the contact face). **Y** is the height past the arm of the highest picked point on
  the hook's side, from the contact face to the tip: with a bevel or a radius on the crest the
  contact face is shorter than the hook (review of #652 at aca6b915). A catch faces the wall, so the
  **root** is the end of the outline that the contact face looks toward; for a bump (faces that
  look both ways) it is the end further from them.
- **Where L ends.** L runs from the root end of the side outline to the contact face of the
  hook. It does not run to the free tip: Fig. 9.01 of Ticona ends L at the hook, and a longer L
  gives a lower strain, so measuring to the tip is on the unsafe side (review of #652, B3).
- **Refused, with the reason:** no pair of broad faces, no hook face, hooks on both sides, a
  bump in the middle of the outline (root end not clear), and an arm whose thickness is not one
  value. The method trusts the outward normals of the faces.
- **One thickness.** From the root to the contact face, no picked broad face may lie at another
  level (every point of a face, not its mean, so a shallow taper is refused), and the faces at
  the two levels must cover the stretch. Up to h at each end may be
  uncovered: a root radius, or a corner radius at the hook. So a taper or a root radius shorter
  than h is measured as the straight arm, and a thick root, a step or a longer taper is refused
  (review of #652 at 626ea07b: h from a thinner part gives too low a strain).
- A pick with no broad faces, no side faces or no hook is refused, and the message names what
  the check assumed: the broadest picked faces are the faces the arm bends across, so the arm is
  wider than it is thick; the hook is in the pick.

**Limits of the method.** A side face that is one face with the wall it stands on (flush) goes
on past the root, and the check cannot see the root there: the arm then measures too long. Pick
arms whose side faces end at the root. The arm is straight and constant in section; a tapered
arm (Ticona's chart factor) is not measured.

**Plastics to limits (review of #652, B2).** The limits are keyed to the ids of
`data/mold/materials.json` (`STRAIN_KEYS` in `crates/mold/src/snap.rs`; a test finds a key that
is no plastic of the table):

| Plastic | Row of Bayer Table 4-1 | One assembly |
|---|---|---|
| `abs` | ABS | 1.8 % |
| `pc` | PC | 4.0 % |
| `pa6`, `pa66` | PA, dry | 4.0 % |
| `pa6-gf`, `pa66-gf` | PA with 30 % glass, dry | 1.5 % |

The table has one PA row (it does not tell PA6 from PA66) and one glass row. The `-gf` plastics
of the table give no glass share, so they take the 30 % row: this is an assumption, and the
finding names the row used. Dry values are used (the conditioned values are higher, 6.0 % and
2.0 %), as the lower limit is the safe one. PC/ABS has a row (2.5 %) and no plastic in the table
yet, so the code does not read it (it is in the cited text of the rule). POM, TPU, PP, PE and PS
have no cited limit: the check shows the strain and no limit.

**Source basis.** The two formula and limit pages were read again in the review of #652
(Ticona p. 67 Fig. 9.01; Bayer p. 86 Table 4-1). `source_checked` rests on that and on the
issue notes. Bayer p. 87 is cited by its own rule, MOLD-SNAP-ROOT, below.

**MOLD-SNAP-ROOT (second pull request).** The p. 87 checks are a rule of their own, so that the
checked pages of MOLD-SNAP stay apart from a page that nobody has re-read: `source_checked` is
false and OPEN-SNAP-ROOT-PAGE asks for the read. It takes the same picked arms.

- **The wall** is measured, not taken as the nominal wall: from just inside the wall's face, one
  arm thickness from the middle of the arm on each of its broad sides, straight through to the other
  side of the wall. The thinner of the two counts. With no wall beside the arm (it goes on from
  the edge of a wall) the thickness is not judged.
- **The thickness:** over 2/3 of that wall is costly, from 1/2 to 2/3 a note. The source gives
  the range; which end is a cost is our own choice, the same as MOLD-GUSSET. When MOLD-RIB already
  reports the same arm as too thick, the finding is a note, so a pick does not count one fault twice.
- **The root radius** is read from a fillet along the arm's width that touches both the arm's
  side and the wall's face, or is 0 for a sharp edge there; the tighter side counts. Under 0.38 mm
  is a note: MOLD-CORNER already reports each such corner as costly with its larger limit.
  A chamfer, or a side that goes on into the wall, gives no radius and no finding.

**Dropped.** The tapered arm (the issue starts with straight arms and leaves the chart to a data
step of its own; a tapered arm is refused, not guessed), finding the arm without a pick, a
cantilever of another shape (annular, torsion).

**Cost to change.** The input contract (`snap_arms` in `Settings`, the MCP schema and the plugin
field) is public: a rename needs a change in all three. The measuring method is local to
`crates/mold/src/snap_arm.rs`; the numbers and the table rows are in `data/mold/rules.json` and
`STRAIN_KEYS`.
