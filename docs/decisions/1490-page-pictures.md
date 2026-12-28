---
issue: 1490
summary: "Each tool page opens with its real output as a picture made at build time; the home page shows a small picture beside each tool"
---

## CamCraftLabs#1490 - a picture at the top of each Labs page

**Decided.** Each tool page of the site opens with one picture or strip at the top: what goes in and
what comes out, made from the real output of the tool at every build of the site, never a drawing of
a result the tool did not give. `scripts/site/heroes.py` runs after the pages are written (after
`topbar.py`, before `versions.py`) and injects the picture into five pages and small pictures into
the home page:

- nc-lint: the `nc-lint` command on the seeded example the page loads, the line with the mistake and
  the finding under it with the manual and page.
- Post checker: the `site-hero-postcheck` command (the rlib of `postcheck-web`, the JSON the page
  reads) on the seeded example: a block the control refuses, with the page of its manual.
- Formulas: the `site-hero-formulas` command (the rlib of `formulas-web`) computes cusp height for
  R = 5 mm and s = 6 mm; the sketch is drawn to those computed sizes.
- Machinability: the first SVG of `machinability render --page` on the `sharp_corner` example part. Its
  problem faces are open to the corner view; those of the `undercut` part are hidden in its slot.
- Moldability: the first SVG of `mold render --page` on the `undercut` example part, with the faces
  without draft and the undercut marked. Both part pictures are cut to the part, and beside them stand
  the headings of the findings in the words of the tool.

The cusp sketch (`hero_draw.py`) is plain circle geometry: the balls stand on the floor, and the build
stops when they do not cross at the height that the formula gave.

The two new crates `crates/site-hero-postcheck` and `crates/site-hero-formulas` are Labs-only
(never folded in): each prints the JSON one web page reads, so the pictures come from the same code
the pages run. They are two crates, not one: the two web modules export the same wasm symbol names
(`input_buffer`, `output_ptr`), and one native binary cannot hold both rlibs (Linux's linker
refuses the duplicate symbols). The pictures are inline HTML and SVG styled by one shared
`labs-hero.css` on the shared `--labs-*` palette, so they follow the light and dark choice of every
page; the tool pages' CSP forbids image files, so nothing is loaded from a file.

The first control of each tool stands on the first screen, on a phone too. A cap on the picture is not
enough for that: the text above it filled the screen. So the site build puts the picture and the form
right after the lead, and the examples line and the privacy box below the first control (`start_first`).
On a phone the picture is smaller and its caption is hidden (the aria-label says what it shows).
`scripts/site/hero-phone-test.mjs` measures it in headless Chrome in CI, at 360, 390 and 1440 px, light
and dark.

**Why.** The issue: of 12 pages, only the plugins page showed what a tool does, and a visitor had to
read to find out. Real output, made by a script, is the rule the issue set: a picture must never
show a result the tool did not give. Building the pictures at site-build time (the way the
machinability and mold example reports are made) keeps them true to the rules of that commit, needs
no stored binary, and is checked by the site job of CI.

**Dropped.** Stored PNG/SVG pictures made once by hand: they go stale and can show what the tool did
not give. A binary inside `camcraft-postcheck` or the two `*-web` crates: those crates keep their
fold-in shape and their wasm-only purpose; separate Labs crates carry the run instead. One crate
for both commands: the two web rlibs clash in one binary (above). Image
files (`<img src=...>`): the tool pages' CSP allows no image but `data:`, and a file per tool is one
more thing to deploy. A picture for the support page and for nc2sc and pdf2sc on the home page:
those tools have no output this repository can make (the support page lists facts; the nc2sc and
pdf2sc pages and their output live in their own repositories, and pdf2sc waits on mkinney/pdf2sc#163),
and a drawing of what they do is exactly what the issue forbids.

**Cost to change.** Another tool joins the site: one hero function and one entry in `TOOLES` of
`heroes.py`, and its page gets the picture at the next build. A different picture: change the one
function; nothing is stored. Fold-in: the two `site-hero-*` crates stay out; the two web crates and
the CLIs are unchanged.
