---
issue: 638
summary: "Bored-hole reach over 5 x D; axial chip room below D / 4 is costly for declared boring, a note when the method is unknown; explicit wall ids declare boring at standard drill diameters; source pages remain unchecked"
---

## CamCraftLabs#638 - Bored-hole reach and chip room

**Decided.** Add MACH-HOLE-BORE to the shared Machinability checks. Diameters
outside the common-drill series or above its largest member (32 mm) are candidates.
The same wall receives either the drill reach rule or the bore reach rule. Bore
wall length over 5 x D is costly; the finding names about 8 x D for solid carbide
and circular milling as another method. Smaller diameters below a step do not
add to the larger wall's measured length.

**Decided.** A blind floor, narrowing cone or shoulder with less than D / 4 axial
room gives a note when the method is unknown, or costly when the wall is explicitly declared as bored. A ray from the wall's centre towards that end measures the
first material, including a cone tip or the bottom of a smaller pilot. Missing
mesh evidence also raises the clearance finding. This measures axial depth, not chip volume,
boring-bar diameter, or the selected cutter. The through-hole suggestion reuses
the outside-face test of CamCraftLabs#274. The automatic through cut uses its
existing flat-floor and 3 mm proximity refusals, checks disappearance of the
chip-room finding, and refuses to cure a reach finding by making a hole through.

**Why.** The issue's false-positive section explicitly makes chip clearance a
note when the machining method is unknown: circular milling does not require
the allowance. This takes precedence over its earlier costly label. The D25.4
and D30 examples are standard drills, so geometry alone cannot distinguish a
bore from a drilled hole at those diameters. `Settings::bored_holes` is a
serde-defaulted list of zero-based wall face ids; CLI `--bored-hole` and MCP
`bored_holes` declare that intent. Non-hole and unknown ids are errors. The
plugin and browser use automatic classification; their dialogs do not provide
this override. Callers must resolve face ids again after topology changes.

**Source.** Bralla (ed.), *Design for Manufacturability Handbook*, 2nd ed.,
McGraw-Hill, 1999, pp. 4.47, 4.52-4.53, as given in CamCraftLabs#638. The pages
were unavailable on this host and were not read in this work. The table keeps
`source_checked: false`, findings say “page not yet checked”, and the source
test permits only this named exception. No book text, manual or private data
is committed. No new dependency.

**Dropped.** Guessing a machining method from a flat floor or a standard drill
diameter: flat-bottom drills and end mills can make those shapes. Calling chip
clearance costly without knowing the method would overstate the evidence.
Automatic relief edits would need checks of the surrounding material and
selected tool; this change provides advice and the existing through cut only.

**Cost to change.** Verifying the book pages can clear the named source-test
exception. A machining-method picker in the plugin/browser would feed the same
settings field. Replacing axial clearance with a tool/volume check would need
new geometry and new regression parts; limits and severities change scores.
