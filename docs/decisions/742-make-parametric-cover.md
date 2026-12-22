---
issue: 742
summary: "Make Parametric's Workshop cover is the desk picture of its panel after Apply (05-applied), released as 0.1.1; pictures.py no longer draws a cover from the plate renders"
---

## CamCraftLabs#742 - Make Parametric: the Workshop cover shows the panel

**Decided.** `docs/cover.png` of the release template is a copy of `docs/images/05-applied.png`, the
panel after Apply on the plugin's own sample plate, with no account name, path or private design in
view. `pictures.py` draws only the two plate renders. The change goes out as 0.1.1.

**Why.** The card showed two renders of a plate and nothing of the plugin; the other two plugins'
covers show their panel. The Workshop file is made at release time, so a listing's pictures change
only with a release.

**Dropped.** Keeping the drawn cover in CI beside the desk one: copying CI's `pictures/docs/` over
the template would then put the plate renders back on the card.

**Cost to change.** Replace `docs/cover.png` (1200 x 900) and release again.
