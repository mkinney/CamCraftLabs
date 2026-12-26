---
issue: 1332
summary: "`square_fit` has three answers: true, false (nothing square goes in, so the round stays first) and not told; the relief goes first only where one of its shapes has room; a `seal_faces` number that the part does not have is an error of the fix"
---

## CamCraftLabs#1332 - Machinability: "nothing square goes in" is an answer

**Decided.**

1. **`square_fit` false is not the same as left out.** With false the round stays the first advice, also where a body of the design would fit or a closed pocket is deeper than the smallest tool reaches. Left out, the check looks at the design as before. This holds in the design's intent, in MCP `square_fit` and on the page, whose box is now a choice of three. The CLI has `--square-fit` only; it has no word for "no".
2. **The reply keeps its type.** `intent.square_fit` in the reply of `rate` stays true or false (`from.square_fit` says whether the design told it), so `reply_format` stays 1. In the settings of an analysis the field is there only when it was told.
3. **The relief goes first only where it has room**, in either shape with the default wall and radius, as it is offered. This holds for all three reasons to put it first, the intent included: an advice that cannot be done does not help. The relief is still listed, with the reason why not.
4. **An unknown seal face is an error** of the fix, before anything is cut. A plain rating does not refuse it: it cuts nothing.

**Why.** The help text of the intent field promised "no: nothing square". A design that keeps `square_fit: false` was written by a person who chose "no".

**Dropped.** (a) A word for "no" in the CLI: nobody asked for it, and the words of the CLI are hard to take back. (b) Make the cuts and only warn about an unknown seal face: the face that the person meant is then already cut.

**Cost to change.** Low: one test each in `squarefit.rs` (`why`) and `relief_fits.rs`.
