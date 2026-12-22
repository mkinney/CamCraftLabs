---
issue: 623
summary: "MOLD-DRAFT-SHUTOFF checks the shut-off faces of a stepped parting line that the user names (`--shutoff`, `shutoff_faces`): least angle to the pull under 3 deg costly, 3 to 5 deg a note (our own severity), design to 7 deg; named faces leave MOLD-DRAFT; two design notes added as sources with the pages of the issue's library pass, not re-read"
---

## CamCraftLabs#623 - MOLD-DRAFT-SHUTOFF on the shut-off faces the user names

**Decided.** The mold check measures the shut-off faces of a stepped parting line that the user
names (`mold check --shutoff F3,F7`, MCP `shutoff_faces`, the plugin dialog's `shutoff_faces`
field). For each one it takes the angle to the pull that three quarters of the face's area
reaches (an area-weighted lower quartile over the face's triangles). A curved face counts as at
a limit when it is up to 0.25 deg under it; a flat face gets no such allowance. Under 3 deg is
costly, from 3 to 5 deg is a note, and the fix designs to about 7 deg. A named face is left out
of MOLD-DRAFT, so one face gives one finding, and a face named twice is checked once. A textured
named face keeps its MOLD-DRAFT-TEXTURE check, because texture can ask more than 5 deg. A name
that is not a face of the part is refused. `mold make` refuses shut-off faces, because it splits
the mold at one flat plane. Shut-off faces with a casting process are refused, because the rule is for injection
molds. The rule gets two more sources in `data/mold/rules.json` (registry entries `draft-notes`
and `plastic-guidelines`, both of kind `datasheet`). Their pages are the ones the library pass
in the issue gives: PDF p. 1 (repeated on PDF p. 17) of the 2007 draft-angle notes, and the
section "Parting lines" of the 2023 Word document, which has no fixed pages. The web sources
(Protolabs, Xometry) stay. A page of the form `section ...` is now shown as is, without "p.".

**Why.** The check models one flat parting plane (#569 dropped stepped parting lines), so it
has no step face to find. When the user names the faces, the rule is usable now, the same way as
show, load and textured faces, and no geometry guess can report a wrong face. Measuring over
the triangles catches a small step face that the surface samples can miss. The first version
took the least triangle, and one sliver decided the face: the review measured the sprue cones
of the stored molds (true 1.2 and 0.46 deg) at 0.0 to 0.4 deg. The lower quartile gives
1.19 and 0.45 deg on them. The facets of a curved face are chords and lean a little less than
the surface (a 5 deg cone in 12 facets measures 4.83 deg), which the 0.25 deg allowance
covers; a plane is exact. The costly limit keeps the
table's checked 3 deg. The two documents agree on 5 deg as the floor and 7 deg as the design
value. The sources give no severity, so making 3 to 5 deg a note is our own choice, and the
rule's `numbers` and the finding say so.

**Dropped.** Finding the step by itself (the part's silhouette at two heights, or step heights
the user gives): this needs a stepped parting model first (`docs/mold-solidcraft-features.md`,
section A). Picking the faces in the SolidCraft viewport: a pick gives SolidCraft's face index,
not the check's face id. Putting the rule in `PART_RULES`: that list needs a test part and a
card sketch that fire on every check, and this rule only fires on faces the user names. This is
the same as MOLD-CORE-PIN.

**Cost to change.** When a stepped parting line is modelled, the found step faces can feed the
same `shutoff::check`, and `shutoff_faces` stays as an override. The two documents were not
re-read for this PR. If a later read moves their pages, only `pages` in `rules.json` changes.
