---
issue: 429
summary: "the link follow-ups: `app.js` (469 lines) split into `options.js`, `dropzone.js`, `intent.js` and `link.js` (366 lines left); the page's address always names the part being checked (cleared on Apply fix and on a refused link); a fault that is no plain message is said; the smoke test holds the pinned commit honest; the Workshop hash match is exact"
---

## CamCraftLabs#429 - the link follow-ups: app.js split, and the address always names the part shown

Follow-up to [429-open-from-link.md](429-open-from-link.md) (PR #479), answering the reviews of that
PR: `app.js` was over the 400-line rule, and the page's address could name a part the page was not
showing.

**Decided.** Four choices.

1. `app.js` (469 lines) is split by moving its four most self-contained blocks out, and stays the
   glue: the run settings to `web/options.js` (`readOptions`), the whole-page drag and drop to
   `web/dropzone.js` (`createDropzone`), the design's machining intent into `web/intent.js`
   (`applyIntent`, the module that already reads the intent), and the link wiring into `link.js`
   (`createLinkFlow`: the address, the box, a part from a link). `app.js` is 366 lines.
2. The page's address (`?url=<link>`) always names the part being checked. It is now also cleared
   when a fix is applied (the page goes on with the changed part, which has no address of its own)
   and when a link fails (the address must not open a part the page is not showing).
3. A fault that is no plain message (no `LinkError`) from `fetchPart` is caught where the link is
   opened and written to the status; the page no longer stays on "Getting the file..." with an
   unhandled rejection.
4. The smoke test holds the pinned commit honest: it compares the part at the pinned commit with the
   file in the checkout and fails when they differ, so `expected.json` keeps describing the part the
   test checks. The Workshop withdrawal check matches a hash exactly (`[].concat`), not as a
   substring, before that part is switched on.

**Why.** The reviews of PR #479 left these open (SHOULD-FIX: `app.js` over 400 lines; the address
left after Apply fix and after a refused link; NITs on the pin comment, the uncaught fault, the hash
match, a comma). The split follows the reviewer's own option for the link wiring, and moves the other
blocks where their concern already lives, so no new seam is invented. The address rule is one
sentence: the address names the part being checked, or nothing.

**Dropped.** Splitting the fix flow or the result display out of `app.js`: both are tied to the
page's run state (the `runs` and `picks` counters, the reader, the shown result), so a split there
would add indirection without a clean seam. A separate module for the intent application: the intent
module already reads the design's intent, so applying it sits beside that. Rewording the pin comment
without the check: the check makes the comment true by construction.

**Cost to change.** The modules take their inputs as arguments (`get(id)`, callbacks), so a different
page can reuse them; `createLinkFlow`'s dependencies (`pick`, `fresh`, `useFile`, `clear`, `say`,
`check`) are the page's contract and would change together with it. Moving the pin: `smoke-link.mjs`
names the commit and the part file; the check's failure message says what to do.

This PR is `Refs #429`, not `Fixes`: the moldability page waits for CamCraftLabs#428 (that page does
not exist yet; PR #478 is open), and the SolidCraft Workshop part stays switched off until the
Workshop's maintainers answer the `ASK:` in PR #479, which needs the owner.
