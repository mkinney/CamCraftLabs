---
issue: 626
summary: "living hinges (MOLD-HINGE): the user marks a hinge by face ids (`--hinge`, MCP `hinges`); the marked faces are left out of MOLD-WALL and MOLD-THICK; costly for a land under 3 x the web, a shoulder radius under 0.38 mm, and with a gate set a gate within one land length or a weld line at the hinge; notes for a web outside 0.38 to 0.51 mm and a material other than PP (EMME361 slides PDF pp. 55-60, pages not re-read; the gate distance is our own choice)"
---

## CamCraftLabs#626 - Living hinges (MOLD-HINGE)

**Decided.** A new rule `MOLD-HINGE` for a hinge that the user marks. No mark mechanism for a
feature existed (gates, show faces and load faces are the nearest: lists of points or face ids in
`Settings`), so the smallest one in the same style is added: `Settings::hinges`, a list of face-id
lists, one list for each hinge (`--hinge F6,F11,F12`, repeatable; MCP `hinges`). The check finds
the flat face opposite the marked flat face, nearest pair first: the web is the gap between them,
the land is the short side of the smaller face's smallest enclosing rectangle (the long side is
the hinge line), and the shoulder radius is the smallest round along the line among the marked
faces and the faces next to them. A mark with no flat face that has a flat face opposite, an
empty mark, an unknown face, or a hinge mark on a casting check is refused with a message. The
marked faces (with the web face and its rounds) are left out of `MOLD-WALL` and `MOLD-THICK`.
Limits in `data/mold/rules.json`: costly when the land is under 3 x the web, costly when the
radius is under 0.38 mm (no round found reads as 0, a sharp shoulder), note when the web is
outside 0.38 to 0.51 mm, note for a material other than PP. With a gate set (`--gate`), costly
when a gate is nearer to the web than one land length, and costly when a weld-line hint (#571)
touches a hinge face. A passing hinge gives no finding. The text of each finding gives web,
land, radius and gate distance against the limits. The check also gives these four readings with
their limits for each marked hinge, one that passes too (`hinges` in the JSON, left out without a
mark). Two marks of one web (its two sides) are one hinge. The suggested gate (MOLD-GATE) keeps
the same distance from each marked hinge, plus 0.1 mm because its place is printed to 0.1 mm, so
the check never suggests a gate that it then calls too near the hinge.

**In the plugin.** The dialog field `hinge` (none, or picked faces) shows `hinge_faces`, where the
user picks the flat face of each web, one face for each hinge; the rounds next to it are found.
The field is shown only for `pick`, so a face selected by a click on a finding never becomes a
hinge. `gate_at` takes gate points, for the gate distance and the weld line. The panel's summary
shows web, land, shoulder radius and gate distance with their limits for each hinge. A pick names
a face by a number that an edit can change, so the plugin keeps the face's plane, middle and area
(`src/hinge.rs`) and finds the face again by them for **Check again**, the fixes and **Make
mold**. When no face fits, the check is refused: it never takes another face, which would leave a
thin wall out of MOLD-WALL. A face still fits when its plane moved at most 0.05 mm, its middle at
most 0.5 mm and its area changed at most 4 times (our own choice: a fix that rounds the shoulders
makes the flat face smaller).

**Land on a turned part.** The first version turned the rectangle in steps of one degree. On a
web 60 mm long, half a degree added 0.5 mm to the land, and a hinge that is too short passed
(both reviews of #669). The rectangle now lies along each edge of the face's convex hull, which
holds the smallest one, so the land does not depend on how the part is turned (`rect.rs`).

**Why.** The issue says to start with the mark because it is reliable; a proposed hinge from the
geometry alone would guess on every thin strip. The weld-line hint already exists and carries the
faces it touches, so the weld check reuses it instead of a second fill estimate. The gate
distance of one land length, the note for a web outside the light-duty range, and the PP note are
the issue's own choices. The source is the EMME361 lecture slides (2021), PDF pages 55 to 60, as
the issue gives it. The pages were not re-read for this rule: the numbers are the issue's own
reading of the slides, and `source_checked` is set on that basis, as for MOLD-BOSS-GAP.

**Dropped.** A hinge proposed by the check (a thin strip between two thicker bodies): needs its
own detector and would raise false marks. A rule that exempts the hinge from MOLD-WALL-UNIFORM
and MOLD-CORNER as well: the issue names only MOLD-WALL and MOLD-THICK, so those two still read
the groove and the rounds of a marked hinge (open gap, to be decided on the issue). A pass note
for a hinge that meets every limit: it would add a finding to a part with no fault. Reading the
weld line on the suggested gate when no gate is set: the issue says "with a gate set".

**Cost to change.** The mark is a `Settings` field with `#[serde(default)]`, so older settings
files still read. The limits are data. The web page has no hinge mark, and there is no SolidCraft
test part (the stand-in strips in `data/mold/test-parts/` come from
`tools/mold-parts/make_parts_hinge.py`).
