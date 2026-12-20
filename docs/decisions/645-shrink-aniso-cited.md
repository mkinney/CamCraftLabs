---
issue: 645
summary: "the along-flow share of the across-flow shrinkage is cited for the glass-filled grades (Beaumont, PDF p. 42: commonly about a fifth, in some cases of strongly linear flow under 6 %) and both cavity scale factors are shown on the MOLD-SHRINK card and in the finding; no per-direction absolute number is added, because the cited table gives classes and an average linear shrinkage, not a number for each direction."
---

## CamCraftLabs#645 - the cited shrinkage numbers of the glass-filled grades

**Decided.**

- `shrink_flow` of `pa66-gf` and `pa6-gf` now carries the checked share of the across-flow shrinkage, from Beaumont, *Runner and Gating Design Handbook* (Hanser), PDF p. 42, whose text says the flow-direction shrinkage of glass fibre filled materials is commonly only 20 % of the cross-direction one and, in some cases of strongly linear flow, less than 6 %. It is a text with both shares, not a `max`: the source names a common value and a lower one seen in some cases, not a limit, and nothing computes with it.
- `shrink_cross` carries the cited fact that the across-flow direction is the one that shrinks more: for `pa66-gf`, Table 3.1 (PDF p. 43) lists PA66 with 30-35 % glass at an average linear shrinkage of 0.0070 in/in with a high level of orientation in thin walls; for `pa6-gf`, PDF p. 44 (the polyamides shrink more transverse to flow; the table has no glass-filled PA6 row). Both are texts, not numbers, because the table gives none per direction.
- The MOLD-SHRINK card and the MOLD-SHRINK-ANISO finding now show both scale factors: the cavity takes (1 + s) across the flow and (1 + f s) along it, with both shares for f from the material's row and their citation, and the advice to confirm s and f with the resin maker or a trial. The finding prints them only for a thin flat or box-like part with a one-way flow. Its notes (a middle gate, several gates, a chunky or L-shaped part) print none, because no direction there is known to be along the flow.
- `mold make` is unchanged: it still refuses the glass-filled grades without `--shrink-pct`, because their `shrink` stays open.
- OPEN-RESIN-SHRINK stays open and now says what remains: a number for each direction in per cent, and a value approved for scaling a cavity for the unfilled nylons, PC and TPU. It keeps that apart from the published reference averages of Table 3.1 (PET glass filled, unfilled nylon 6 and 6-6, PC and others), which are for the owner to weigh.

**Why.** The pages were read in the library copy on 2026-12-19 (PDF pp. 41-47). The cited table gives, per resin, the direction class at two thicknesses and one average linear shrinkage; it gives no shrinkage number for each direction. The only per-direction numbers on the cited pages are the shares on PDF p. 42, so those are the numbers the data now carries.

**Dropped.** Deriving a per-direction number by splitting the average linear shrinkage with the 0.2 share: the table does not say the average is the mean of the two directions, and the derived number would look cited but is not. Filling `shrink` of `pa66-gf` from the table's 0.0070 in/in: it would change the cavity `mold make` cuts, and the table's own note says the data are for reference only; that is an owner decision, left open.

**Cost to change.** When a checked per-direction number arrives, it replaces the share and the note in `materials.json` and the two lines of the MOLD-SHRINK card; OPEN-RESIN-SHRINK tracks it.
