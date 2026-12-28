---
issue: 1511
summary: "A low window gets a smaller picture and no caption, so the start control stands on the first screen at 1366 x 650; the browser test carries the low sizes"
also_issue: 1490
also_summary: "The last in-repo item of the page pictures: the button to start stays visible on a low laptop window too"
---

## CamCraftLabs#1511 - the start control on the first screen at a low window

CamCraftLabs#1490 asks that the button to start stays visible without scrolling. The page
pictures of #1507 stood on every size the phone test then knew, but at 1366 x 768 the start
control of Machinability and Moldability was cut off by 18 px, and at 1366 x 650 it and the
formula list of Formulas were below the screen (the triage of #1507, moved here).

**Decided.** A `max-height: 860px` media query in `scripts/site/hero.css` gives the low window a
smaller picture: the part picture is held at 180 px wide and 120 px high, the cusp sketch at
210 px wide and 105 px high, the caption is hidden (its words stay in the `aria-label`, as on a
phone), and the banner, card padding and card margin take the phone's smaller values. The block
stands before the phone block, so a small screen keeps the phone's own smaller picture. The two
reported sizes (1366 x 768 and 1366 x 650) join the sizes of `hero-phone-test.mjs`, so CI holds
the start control on the first screen at them, on all five pages, light and dark.

**Why.** The picture is the one block of the first screen that can give room without losing what
the page is for: the tool's first control stays the first thing to press, and the picture still
shows the real output with its marked faces (120 px is the size the phone already reads well).
The failure measured a height, not a width, so the query is on `max-height`. 860 px covers every
window the issue names with room to spare; above it the full picture stands and the start control
has at least 40 px to spare up to 900 px. The drawings stay above the sizes the phone test calls
readable (80 px high, 120 px wide).

**Dropped.** Shrinking the lead or the heading: the lead is what the page says it is, and the
heading names the tool. Moving the picture below the form: the picture is what a visitor reads
first (#1490), and the form would push it out of sight instead. A smaller picture only on the two
part pages: the same failure measured on Formulas, and one rule for all five pages is simpler.
Hiding the caption at every size: it is the picture's own explanation on a roomy screen.

**Cost to change.** The sizes and the 860 px threshold are a few numbers in one media query; a
new failure size joins `SIZES` in `hero-phone-test.mjs` and CI measures it. No page structure
changes, so nothing else follows.
