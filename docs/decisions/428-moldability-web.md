## CamCraftLabs#428 - The mold checks as a web page

**Decided.**

- The part checks of `mold check` (injection molding and gravity casting) go public at `labs.craftydevs.org/moldability/`, as an evaluation page like the others ([88-publishing-ok.md](88-publishing-ok.md), [338-labs-pages.md](338-labs-pages.md)). The file stays in the browser: the page has the content security policy of the machinability page and fetches only its own files; a test reads every script for it.
- The viewer, the finding cards, the theme, the drop code and the style are the machinability page's files, copied at build time. `crates/machinability-web` gives its STEP reader and its WebAssembly interface as a library; its own exports sit behind a default feature that the mold module leaves out.
- STEP and STL are read. The STL reader is our own, with no new dependency. It refuses a mesh that is not closed instead of repairing it. It joins flat neighbours into one face and calls a run of at least 3 flat strips, with steps of at most 35 degrees, a cylinder when they fit one circle: the corners of a cylinder lie on its circle, so a 16 times looser tolerance finds about the same face, while a few strips of a cone, a ball or a fillet ring grow with the tolerance and are refused. Those walls are one smooth face, with no corner inside it. Known limits: a round face that turns by less than 10 degrees, or that is about as short as the first strip of a fillet beside it, can be missed; on a fillet with steps under about 0.02 mm (R0.5 in more than 40 steps), the rounding of the file's numbers can still hide the fillet or give a false corner. The unit is a setting (millimetres or inches), because the file names none; the page says which unit it took and shows the part's size.
- A SolidCraft design is not read; the page points to the plugin.
- Each case of `data/mold/expected.json` gets an example report, made from the stored parts on every site build. The output check accepts the source hosts of the mold data as it does those of the machinability data, and no longer takes a file name ending in `.step`, `.stp` or `.stl`, or the exact SolidCraft command `solid.draft`, for a host name; every other dotted name is still refused.
- A fix in the check itself: `is_sharp` compared face normals from the mesh, so a fillet that meets its walls smoothly could be reported as a sharp inside corner. It now takes a cylinder's own radial normal. The findings of the stored test parts do not change.

**Why.** The issue asks for the same shape as the machinability page. One source of the shared scripts keeps the two pages alike. An STL with holes has no inside, so wall and undercut rays on it can pass silently over a real problem; a refusal is visible.

**Dropped.** A copy of the viewer for this page; an STL crate (the format is small, and the face finding would still be ours); guessing the STL unit from the part's size; repairing open meshes; planning a mold on the page (it needs a machine, and there is no default one).

**Cost to change.** The answer of the module (`{check, cards, faces, reader}`) is read by this page only. A further STL surface kind (cone, sphere) is a change of `src/round.rs`.
