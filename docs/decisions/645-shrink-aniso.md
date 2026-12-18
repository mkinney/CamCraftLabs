## CamCraftLabs#645 - warp of glass-filled resins (MOLD-SHRINK-ANISO)

**Decided.**

- The rule fires without a shrinkage number for each direction. `shrink_flow` and `shrink_cross` stay open (OPEN-RESIN-SHRINK): the author of this change could not read the cited table, and copied no number from the issue's summary. The finding gives DARCOM's checked share and direction, and says that the numbers are missing.
- The pages of the rule (Beaumont, PDF pp. 42-44; Malloy, p. 77) come from the library pass of CamCraftLabs#647, which records that every page was read. The author did not re-read them.
- "One way" is our own estimate: one gate within a quarter of the part's long side from an end, or no gate set. A middle gate or several gates give a note, not a costly finding.
- The issue asks for "flat or box-like". The shape is not judged, so a chunky part over 50 mm long is reported too.

**Why.** A warning with a known direction is useful now. A scale factor that nobody has checked would change the cavity that `mold make` cuts, so none is added and `mold make` is unchanged.

**Dropped.** Judging the shape from a wall-to-length ratio: no source gives one. Using the gate that `mold make` chooses: the part check runs before it.

**Remains.** The two shrinkage numbers per grade from the cited table, and both scale factors on the MOLD-SHRINK card.
