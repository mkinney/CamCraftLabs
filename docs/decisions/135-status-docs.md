---
issue: 135
summary: "the status documents name the completed follow-ups (#135 and #184) and the one remaining human step (the terminal look), not #31; the real-run README says the set holds its first card; a site test pins the status text"
---

## CamCraftLabs#135 - the status documents name the follow-up

**Decided.** The review-card and review-tui status text names CamCraftLabs#135 and its recorded follow-up CamCraftLabs#184, not CamCraftLabs#31, for the work this issue picked up: CamCraft's own render pairs in the card and inline in the `v` view, cl-check in the card, the digest queue, and the real-run card set. The real-run README says the set holds its first card. The one remaining step is the human look in kitty, WezTerm and iTerm2; a site test pins that status text.

**Why.** The code items are on main (PRs #203, #205, #206, #210, #211, #241), the real-run acceptance increment merged as PR #365, and #184 recorded and committed its first card in PR #388. The root README still told readers that images from CamCraft's own render, the digest queue and a real run remained under #31, and the real-run README still said the set was empty until a card was committed. The issue's Done means say the proposal documents name the follow-up, not #31.

**Dropped.** Leaving the stale status text in place because the code is done: a reader of the root README or the real-run README would be given the wrong state of the tool. Reopening #184 or recording another card here: its first card is committed and its remaining terminal look is a human step, not this PR's work. Closing #135 by a code change: the issue is shut by hand after its last sub-issue, and that is the owner's call.

**Cost to change.** When the terminal look is filled in, the table in the real-run README and the status sentences change with it; the test only requires the follow-up names and the absence of the stale "remains under #31" and "empty set" claims.
