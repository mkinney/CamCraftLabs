## CamCraftLabs#289 - machinability materials: grouped list, shop names, more metals, plastics, woods and composites

**Status.** Labs work for CamCraftLabs#289. Every book named here is a library copy, read for this PR on the printed page given; no web page was read. Points that need the owner are at the end.

**Decided.**

1. **One list, in one order, for every front end.** `data/machinability/materials.json` gets a `list`: the groups Aluminium, Copper alloys, Steel, Stainless, Cast iron, Titanium and nickel alloys, Plastics, Wood and composites (the order of the issue), each with its ids from the easiest to the hardest to cut. `machinability materials`, MCP `list_materials`, `material::ids()` (the plugin's dialog) and the page's `<optgroup>`s all follow it; `crates/machinability-web/tests/page_options.rs` checks that the page has the same groups, ids, names and search words. The default stays `aluminum-6061` (`Aluminium 6061-T6`), first in the list.
2. **Names that shops use, and search words.** The names carry them (`Mild steel 1018 (cold-rolled / CRS)`, `Free-machining steel 12L14 (leaded)`, `Delrin / acetal (POM)`, `Acrylic (PMMA)`, `UHMW / HDPE`, ...); `also` holds more words a search finds (trade names such as Plexiglas or Micarta, UNS numbers). One search rule everywhere: each word of the query is in the name, id, group or `also` (`material_list::matches`, `web/materials.js`).
3. **The ratings and where they come from** (percent of B1112; Machinery's Handbook is the 28th ed., TMEH is Vol. VI, 4th ed.):

| Material | Rating | Source (printed page) |
|---|---|---|
| Aluminium 6061-T6, 6063 | 190 | TMEH Table 11-1 p. 11-4: 6061-T and 6063-T 1.90 |
| Aluminium 2024-T3 | 150 | TMEH p. 11-4: 2024-T 1.50 |
| Cast aluminium A356 | 140 | TMEH p. 11-4: A-356-T 1.40 |
| Aluminium 7075-T6 | 120 | TMEH p. 11-4: 7075-T 1.20 |
| Free-cutting brass C360 | 300 | TMEH p. 11-5: free-cutting brass 3.00 |
| Bearing bronze C932 | 210 | Machinery's Handbook p. 516: C93200 70 with free-cutting brass = 100 (p. 517); x 3.00 for free-cutting brass on B1112 (TMEH p. 11-5) |
| Copper C110 | 60 | TMEH p. 11-5: electrolytic tough-pitch copper .60 |
| Tool steel O1, A2 (annealed) | 44 | Machinery's Handbook p. 1001: 70 ft/min with HSS, against 160 ft/min for 1212 at 150-200 HB (p. 997) |
| Gray cast iron | 70 | TMEH p. 11-3: cast iron (gray pearlitic, 190 BHN) .70 |

TMEH p. 11-2 says what the ratings are: relative cutting speeds for the same tool life, with SAE 1212 as the base (its Table 11-1 lists B-1112 at 1.00). That is why a ratio of two Machinery's Handbook turning speeds is used for O1 and A2, which no book in the library rates in percent: the speeds are for the same tool material, feed and depth (Tables 1 and 2), at the hardness of the annealed tool steel and of 1212 at 150-200 HB. Machinery's Handbook Table 9 (p. 454) grades their machinability C (O1) and D (A2) of A to E, so O1 is listed before A2. The C932 number is the product of two books' figures, written out in its `rating_source`. Our check of the method: the same two tables give 1018 about 110/150 = 73 and 1045 about 85/160 = 53, next to the 70 and 50 that the list had.

**Aluminium and brass moved to TMEH.** The list orders a group by rating, so a group must use one table: Bralla gives all wrought aluminium 300 and does not list 6063, 2024 or A356, while TMEH lists each alloy. 6061 and 7075 change from 300 to 190 and 120, brass from 220 to 300; Bralla's figures stay in `rating_source`. No score changes: all of them stay at or above 100, where the factor is 1.

4. **Plastics, wood and composites have no rating** (factor 1), as before for plastics. Their order inside the group comes from the words of the sources, not from a number: plastics after Machinery's Handbook Table 8 (p. 600: polyethylene "easy to machine", acetal, nylon and PTFE "easy to drill", acrylic "with lubricant", polycarbonate "some gumming", PVC "tends to become gummy"), with G10/FR4 last (glass fibre needs carbide, TMEH p. 15-20); wood after Bralla Table 2.4.3 (p. 2.96: white pine best, birch average, sugar maple and oak poorer with hand tools), MDF between plywood and hardwood (our own place: no book rates it), then phenolic laminate and carbon fibre (TMEH p. 15-24: poor or costly machinability of fiber composites).
5. **Rules that depend on the material.**
   - **Thin walls.** Soft plastics (UHMW / HDPE, ABS, PVC, acrylic) take the plastics' factors: 1.5 x `min_wall` and 2/3 of `max_hole_ratio` (the values and sources of CamCraftLabs#33; Machinery's Handbook p. 597: a plastic's modulus is 2 to 10 % of a metal's, so it deflects more). **Wood, plywood and MDF take 1.5 x `min_wall` too. That factor is our own:** no book in the library gives a least wall for machined wood; the reasons are the same low stiffness and the splitting along the grain (Bralla p. 2.95: strength depends on the grain direction). Wood keeps the default hole depth: no source gives a lower one. G10/FR4, phenolic and carbon fibre keep 1.0: they are stiff laminates, and their risk is the layers, which the note names.
   - **Sharp corners, radii, undercuts, setups and the other geometry rules are unchanged** for every material: a round cutter leaves its radius in wood and plastics too.
   - **Notes, not score.** Wood, plywood, MDF, hardwood, G10/FR4, phenolic, carbon fibre, acrylic and PVC carry a `note`, which the MACH-MATERIAL finding shows as a note that takes no points (the rule title is now "Work material is slow to cut or needs care"): dust collection at the spindle (Filson et al. p. 147; TMEH pp. 15-20; Fitzpatrick p. 93), tear-out by bit type and end-grain splintering by feed direction (Filson et al. pp. 153-155), heat in packed chips (Filson et al. p. 142), interlocked grain and mineral deposits (Machinery's Handbook p. 387), voids in plywood (Filson et al. p. 128), layers that split (Machinery's Handbook p. 1127), PVC gumming and the 120-degree point for acrylic and PVC (Machinery's Handbook pp. 598, 600). No source gives a score change for them, so none is made.
6. **The source check covers the materials.** Each `; ` part of a `rating_source` or `note_source` starts with a source of the MACH-MATERIAL rule in `rules.json`, and a book part gives its printed page (`material_list::check`, `tests/materials.rs`). The rule's `source` and `pages` add Machinery's Handbook 28th ed., TMEH Vol. VI, Filson, Rohrbacher and Kaziunas France (Design for CNC) and Fitzpatrick, and Bralla's wood pages; the checklist in `docs/machinability.md` shows the same pages.

**Dropped.**
- **A36 hot-rolled steel.** No book in the library rates it, gives its turning speed or says which AISI grade it machines like (searched: Bralla Table 1.4.14, TMEH Table 11-1, Machinery's Handbook 28th and 29th ed. Tables 1-2 and the index, the McGraw-Hill Machining and Metalworking Handbook 3rd ed., Fitzpatrick). Using the 1018/1020 number would be a guess, so A36 is not in the list. It needs a source (see below).
- **MIC-6 cast plate.** Not found in the books; the issue allows A356 in its place. A356's `also` does not name MIC-6, because no source says that they machine alike.
- **A rating for plastics and wood.** Machinery's Handbook Table 3 (p. 388) gives the per cent of good pieces by operation for hardwoods, a quality measure, not a speed against B1112; it is cited for the hardwood note only.
- **Building the page's list from the WebAssembly module** (as the machine picker does). The list is short and fixed, so it stays in `index.html`, where it shows before the module loads; a test keeps it equal to `materials.json`.

**Cost to change.** A new material is one entry in `materials` and its id in a `list` group, one `<option>` in `index.html`, and its source pages in the MACH-MATERIAL rule if the book is new; the tests say what is missing or out of order. The wood wall factor is one number per wood entry.

### Needs the owner

- **A36:** a source for its machinability (a book page or a web page with the date read). With it, A36 is one entry (`steel-a36`, `Hot-rolled steel A36`, `also` HRS and hot rolled) in the Steel group.
- The wood wall factor 1.5 and the place of MDF in the list are our own choices.
