# MACH-SHEET-BEND

**Check.** on a bent sheet part: a bend whose inside radius is under `k` x the thickness, the least radius of the sheet metal (CamCraftLabs#642). `k` is `bend_k` of the material in `materials.json`, by thickness, for a bend across the rolling grain; the finding also gives the limit along the grain. Two materials have it: `steel-sheet` (half-hard, our own default temper) and `aluminum-1050-h14`. With any other material the MACH-SHEET-PART finding says that the bend radius is not checked. A bend with no inside radius is found by its outside: a round of the thickness about the inside edge, or, in a part with another bend, a square corner

**Severity.** costly; will fail with no inside radius
