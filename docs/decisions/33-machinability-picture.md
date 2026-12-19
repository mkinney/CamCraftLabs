---
issue: 33
summary: "machinability picture: own SVG from the mesh with severity colours and numbered dots, eight views, static local HTML page, MCP `render_findings`"
---

## CamCraftLabs#33 - machinability: the picture with findings marked, a local page, MCP `render_findings`

**Decided.**

1. **The picture is an SVG made by our own code from the reader mesh** (`render.rs`). Orthographic projection, back faces dropped, triangles sorted far to near (painter's algorithm), flat shading. Faces that a finding names are coloured by the most serious severity that names them; each finding has a numbered dot at its point, numbered in the order of the findings list. Eight views: `iso`, `iso-back` (the opposite corner, for faces the first hides), `top`, `bottom`, `front`, `back`, `left`, `right`.
2. **Colours are the Okabe-Ito set** (will fail vermillion, costly orange, note blue, unsafe reddish purple), published as colour-blind safe. Colour is never the only carrier: the dot has its number and a tooltip with the rule id and the text of the finding, and the page lists the same number with the severity word.
3. **MCP tool `render_findings`** takes the inputs of `analyze_part` plus `view` and `format` (`svg` default, or `html`) and returns the SVG or page as text content. The CLI has the same: `machinability render <part> [--view V] [--page]`.
4. **The local page is one static HTML file** (`page.rs`): score, verdict, setups, the deductions, two pictures (`iso` and `iso-back`) and the findings with where, why (measured against limit, source) and suggestions with trade-offs. It has no script and no outside request, and its content security policy (`default-src 'none'`) enforces that, so the part never leaves the computer. This is the first slice of the web page of the issue; it is made by the command, it does not take a dropped file yet.
5. **No new dependency.** The code uses `std` and the `serde_json` and `findings` crates that the crate already has.

**Why.** The issue wants "a picture with the findings marked". An SVG is text: it needs no image library, it diffs in review, an agent can pass it on, and a browser shows it without a script. The painter's algorithm is enough for parts of a few hundred triangles and keeps the code near 200 lines; a z-buffer or a BVH is local to `render.rs` if a part needs it. A second corner view is cheap and answers the question the first view cannot (an undercut face faces away from the viewer).

**Dropped.**
- *A PNG from the tool* (MCP image content): needs a rasteriser dependency. The SVG is returned as text; a client that wants a PNG can rasterise it. Revisit if a client cannot show SVG.
- *An interactive 3D view (WebGL or WebAssembly) and a dropped file*: bigger; they need the browser-side STEP reader choice that CamCraftLabs#33 leaves open. See "What remains".
- *A small web server* (`machinability serve`): a static page from the command does the job without a server dependency and without an open port.
- *Exact hidden-surface removal*: the painter's algorithm can order two crossing triangles wrongly; the pictures are for finding the place, not for measuring.
- *Hiding the dots of findings that sit on hidden faces*: the dot is always drawn; the second view and the list name the place.

**Cost to change.** The colours and views are in one file each. The page and the SVG are strings, so a later interactive page can reuse `render::svg` for its static fallback.

**What remains of CamCraftLabs#33.** The interactive 3D page that takes a dropped file, in the browser (WebAssembly, a STEP reader that runs there); publishing on craftydevs.org (owner's OK). Reading `.solidcraft` files through SolidCraft headless and making the test parts there. The checks "small features" (text, engraving width) and thin cylindrical walls. The page numbers of the sources.
