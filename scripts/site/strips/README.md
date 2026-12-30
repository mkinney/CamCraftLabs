# The strips of three pictures

Three pictures say what a SolidCraft plugin does, on the page `/plugins/`; the page `/machinability/` has the strip of its plugin at the top. The words are the `[[strip]]` entries of `../plugins.d/<name>.toml`; `../strips.py` puts them into the pages. No picture shows a window of a program.

| Picture | What it shows |
|---|---|
| `machinability/part.webp` | our example part, a mount for a small motor |
| `machinability/problem.webp` | the same part; the walls of the pocket whose square corners our check found are blue, with a ring round them |
| `machinability/fixed.webp` | the same part after the fix of the check; the new round corners are green, with a ring round them |
| `moldability/part.webp` | our example part, a cover for electronics |
| `moldability/problem.webp` | the same part; the sides of the rib that our check found too thick are blue, with a ring round them |
| `moldability/mold.webp` | the two halves of the mold for this part, laid open; the faces that form the part are green |
| `make-parametric/plate.webp` | the plugin's sample plate |
| `make-parametric/names.svg` | four of the names and values that the plugin gives for that plate |
| `make-parametric/changed.webp` | the plate with `plate_length` 140 mm and `fillet_radius` 10 mm |
| `nc2sc/program.svg` | eight lines of an example program |
| `nc2sc/part.webp` | what the program cuts, with the toolpath |
| `nc2sc/design.webp` | the design, drawn by SolidCraft |

## Where they come from

- **Machinability and Moldability.** The motor mount and the cover are our own parts, drawn from SolidCraft models that are not in this repository. So these six pictures are stored, and nothing here makes them again or compares them with the checks of today. The marks are what our check found; the colours and the rings are ours. The walls of the cover have 1.5 degrees of draft, measured on the finished part.
- **Make Parametric.** The two plates are SolidCraft's renders `01-plate-as-drawn.png` and `02-plate-after-the-change.png` in `release/solidcraft-make-parametric/repo/docs/images/`, cut to the plate, with a clear ground. `names.svg` is written by hand; `../test_strips.py` compares its values with `crates/make-parametric-plugin/designs/plate.json`.
- **nc2sc.** The three pictures are those of [nc2sc's web page](https://github.com/mkinney/nc2sc/tree/c43556852190e37d2a253dc13be70561bfba4a61/web/pictures), copied unchanged at that commit. Its README says how they are made. Licence: Apache-2.0, as its repository.

Each picture must be below 40 kB; `../strips.py` refuses a larger one.
