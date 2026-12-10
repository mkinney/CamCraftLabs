## CamCraftLabs#135 - inline display of CamCraft's own render pairs in the `v` view

Parent: CamCraftLabs#135, the follow-up of CamCraftLabs#31. The render pairs
themselves are decided in [135-render-images.md](135-render-images.md)
(CamCraftLabs#183); the inline machinery they ride on is decided in
[182-inline-images.md](182-inline-images.md) (CamCraftLabs#182).

**Decided.**
- The `v` view of `review-tui` places the render pairs of CamCraft's own
  render (`images/<case>__<n>-<operation>.before.png`, `.after.png`) as
  inline images under the plot PNGs, in the same 48 x 16 cell boxes, through
  the same kitty (kitty, WezTerm) and iTerm2 escapes and the same fit rules
  (whole image at the current scroll, room for both sides of the pair). Each
  pair gets a title line `=== <case> <operation>`, the operation as
  review-card wrote it in the file name (its spaces and punctuation as `_`).
- A card of status `image` with render pairs but no plot PNGs goes inline
  too; the "Feed moves in XY only" line stays with the plots that drew it.
- The card's notes (`pictures.notes`, why a side is the blank stand-in) stay
  as text under the pairs, in both branches.
- The fallback is unchanged: no protocol, a `text` card, or no PNG pair at
  all keeps the block plots, with the render pairs listed by name under them.
- The real-run acceptance (`crates/review-tui/tests/real_run.rs`) now also
  requires that at least one `images/` file is placed inline for each
  protocol, so a committed real-run card cannot pass with the renders only
  listed.
- The card format, `review-card` and the escapes do not change: this is the
  view of what `review-card build` already writes.

**Why.** The Done means of CamCraftLabs#135 asks for the inline display of
CamCraft's own render in kitty, WezTerm and iTerm2, with the block plot as
the fallback; before this the pairs were only listed by name
(`docs/review-tui.md`, "Not done yet"), which no test pinned. The placement
machinery of CamCraftLabs#182 is file-driven, so the renders reuse it with no
new escape, size or protocol, and the real-run acceptance now holds the two
items of CamCraftLabs#135 together on every committed card.

**Dropped.**
- A different cell box for the 640 x 480 renders (they are 4:3, the plots
  3:1): the terminal scales each image into its box and iTerm2 letterboxes it
  (`preserveAspectRatio=1`); one box keeps the view, the fit rule and the
  tests one.
- Hiding a pair whose side is the blank stand-in: the blank PNG is the
  card's own record of the refusal, the note says why, and a hidden pair
  would make the view disagree with the card.
- Keeping the name list in the inline branch as well: the images carry the
  same names in their titles; the list stays for the fallback, where there
  are no images.
- A text alternative beyond the notes for readers without a protocol: out of
  scope, as in CamCraftLabs#182.

**Cost to change.** A different box per image source is a per-source
`(cols, rows)` in `plots::view` and `plots::render_images`; the fit rule and
the escapes do not change. Dropping the inline renders is removing one call
in `plots::view`.

**Sources.** Our own code; the two protocols are the ones pinned in
182-inline-images.md. The look in real kitty, WezTerm and iTerm2 windows is
not checked here; it stays with the real run of CamCraftLabs#184.
