---
issue: 135
summary: "the render-acceptance increment re-cut as a fresh one-commit PR from main (content identical to PR #252's reviewed head, plus this file): #252's history carries a commit whose message holds the closing keyword for #135, so merging it would close the issue before its last sub-issue #184 closes, and a force-push is not allowed; the PR is `Refs #135` and says what remains"
---

## CamCraftLabs#135 - the render-acceptance increment re-cut as a clean one-commit PR

**Decided.** The remaining increment of CamCraftLabs#135 - `tests/real_run.rs` requires at least one `images/` render pair placed inline for each protocol (a committed real-run card cannot pass with the renders only listed), the tall-screen placement test in `tests/images.rs`, and the fixture README wording - ships as a fresh one-commit PR from current main, `Refs #135`, with content identical to the reviewed head `31e6c6e` of PR #252 plus this file. PR #252 stays open for the owner.

**Why.** PR #252's history carries commit `22c5d03`, whose message holds the closing keyword for #135, so a default merge of #252 would close #135 - but #135 closes by hand only after its last sub-issue #184 closes (the 2026-12-09 split comment on #135; AGENTS.md: a PR that completes an issue carries the closing keyword in its body, a PR that does only part of it carries `Refs #N` and says what remains). The fix rounds on #252 (2026-12-11) left the matter to the owner because repairing #252 in place needs a force-push or a history rewrite, which is not allowed here, and the owner had not answered the ASK on #252. The independent review of #252 listed "a fresh one-commit PR from main" as an option. Main has not touched the three files since #252's merge-base `b470dc6`, so the re-cut applies as is.

**Dropped.** Repairing #252 in place (needs a force-push, not allowed). Waiting for the owner to squash-merge #252 with an edited message (the increment stays unlanded; no owner reply on the ASK). A second decision file for the render feature (main's `135-render-inline.md` stands for that; this file records the re-cut only). The two NITs of the #252 review (tightening `contains("images/")` in `real_run.rs`; the tall-screen test also passing on main): keeping the content identical to the reviewed head is what makes the re-cut reviewable, so they stay small follow-ups.

**Cost to change.** If the owner prefers #252, close this PR and merge #252 with a hand-edited squash; nothing depends on the re-cut branch. The NITs, if taken up, are separate one-line changes.
