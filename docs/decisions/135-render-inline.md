---
issue: 135
summary: "CamCraft's render pairs (`images/*.png`) inline in the `v` view with an image protocol, 48 x 18 cells each (the render's 4:3), under a `<case>: <n>-<operation>` title, notes after the last pair; plot pairs keep their own rule; without a protocol the pairs stay listed by name"
---

## CamCraftLabs#135 - CamCraft's render pairs inline in the `v` view

**Decided.**
- With an image protocol (kitty graphics protocol for kitty and WezTerm, iTerm2 inline images; detection as in [182-inline-images.md](182-inline-images.md)), the `v` view shows CamCraft's own render pairs (`images/*.png`, CamCraftLabs#183) inline under the toolpath plots. This changes the view rule of [135-render-images.md](135-render-images.md), which listed the pairs by name only.
- Each pair has a title line `=== <case>: <n>-<operation>`, made from its file name, then the before/after header, then before at column 0 and after at column 51 inside the border, 48 x 18 cells each. The card's notes follow the last pair.
- The plot pairs keep their own rule: inline only when the card has plot PNGs, else block plots. A card whose `image` status comes from the render alone shows block plots with the render pairs inline under them, and the view title says `block plot`.
- Without a protocol, the view does not change: block plots, and the render pairs listed by name.
- A blank side (the one-pixel PNG of `render::BLANK_PNG`) is placed like any other side. Its note says why it is blank.

**Why.**
- The issue's first item asks for CamCraft's own before/after render and for its inline display in those three terminals, with the block plot as the fallback. The plot PNGs were already inline (CamCraftLabs#182); the render pairs were the part left ([issue comment](https://github.com/mkinney/CamCraftLabs/issues/135#issuecomment-7595196840), and `docs/review-tui.md`, "Not done yet").
- The 48 x 18 box: `render.camscript` renders 640 x 480 (4:3). On the 8 x 16 pixel cell that `image::PIXELS` assumes, 48 columns are 384 pixels and 18 rows are 288 pixels, which is 4:3. Using the plot's 48 columns keeps a pair as wide as a plot pair, so the existing "room for both sides" check (99 columns plus the border) holds for both.
- The same placement code and the same "whole or not at all" rule as the plots (`ui::images`), so scrolling and clearing work as they do for the plots.

**Dropped.**
- A second key or a separate view for the render: one `v` view with everything on the change is what the issue's `v` names.
- Leaving out the blank side: the pair would lose its position, and the note under the pairs already names the side and the reason.
- A larger box for the render: it would not fit both sides in the 101-column view.

**Cost to change.** The box is `plots::RENDER_CELLS`. If CamCraft's render size changes in `scripts/render.camscript`, only that constant changes. Seeing the images in a real terminal is CamCraftLabs#184.
