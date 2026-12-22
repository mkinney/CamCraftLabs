---
issue: 645
summary: "warp of glass-filled resins (MOLD-SHRINK-ANISO) fires without a shrinkage number per direction (unread table, still OPEN-RESIN-SHRINK); \"one way\" flow is our own estimate from the long side and the gates; \"flat or box-like\" is our own measure (wall to long side, outline to hull), other shapes get a note."
---

## CamCraftLabs#645 - warp of glass-filled resins (MOLD-SHRINK-ANISO)

**Decided.**

- The rule fires without a shrinkage number for each direction. `shrink_flow` and `shrink_cross` stay open (OPEN-RESIN-SHRINK): the author of this change could not read the cited table, and copied no number from the issue's summary. The finding gives DARCOM's checked share and direction, and says that the numbers are missing.
- The pages of the rule (Beaumont, PDF pp. 42-44; Malloy, p. 77) come from the library pass of CamCraftLabs#647, which records that every page was read. The author did not re-read them.
- "One way" is our own estimate: one gate within a quarter of the part's long side from an end; with no gate set, the suggested gate of MOLD-GATE. A middle gate or several gates give a note, not a costly finding.
- The issue asks for "flat or box-like". Our own measures, with no source: the nominal wall is at most a tenth of the long side, and the outline along the pull covers at least three quarters of its convex hull. Any other shape gives a note.

**Why.** A warning with a known direction is useful now. A scale factor that nobody has checked would change the cavity that `mold make` cuts, so none is added and `mold make` is unchanged.

**Dropped.** Assuming an end gate when none is set: it contradicts the gate that the same report suggests. Using the gate that `mold make` chooses: the part check runs before it.

**Remains.** The two shrinkage numbers per grade from the cited table, and both scale factors on the MOLD-SHRINK card.
