## CamCraftLabs#639 - Full-width slot depth screening

**Decided.** Add MACH-SLOT-DEPTH to the shared analysis. Reuse the air-gap floor probes, then require opposite parallel planar walls longer than twice the perpendicular gap, and a width within 10% of a common end mill from slotfix. Use perpendicular plane separation rather than the ray's oblique distance. This is an assumed full-width operation: the report says a smaller cutter with side passes may be suitable. Both walls and the floor are marked. The general deep-pocket check still runs.

**Why.** The issue supplies Bralla (ed.), Design for Manufacturability Handbook (2nd ed., 1999), p. 4.69, rule 13, for a mild-steel slot depth of at most the cutter diameter. The page was not opened in this work: source_checked remains false, explicitly exempted from the checked-source gate until verified. No handbook text or files are copied. Extending the 1:1 limit to ISO P/M/K/S is our conservative screening choice, not a book claim for each alloy. materials.json adds optional slot_depth_ratio: 1.0 for those groups and null elsewhere; null retains the configured max_depth_ratio. No dependency is added.

**Dropped.** Inferring the actual machining strategy from geometry: the B-rep does not encode tool selection or cutting passes. Automatic widening from this new finding is deferred: the existing widen action checks the general pocket ratio, so it is not advertised as resolving this material-specific rule. The report supplies manual design/process suggestions.

**Cost to change.** Tune the material rows or the slot classification and update geometry regressions. Through channels without a floor and nonplanar/drafted side walls are outside this detector. The check inherits the existing sampling limits of pocket_floors.
