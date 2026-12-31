---
issue: 1615
summary: "The support lists, the reference run and the lint results move to CamCraft v0.34.0; a missing lint row or post fails a check; the support page is a prototype everywhere"
---

## CamCraftLabs#1615 - The support page follows the release, and says what was checked

**Decided.**

- Both lists, the reference run of LABS-TP1 and the nc-lint results are of one commit: CamCraft v0.34.0,
  `bd18d80c222137b0524f2539fe69a41881d2aeb4` (2026-12-28). 34 posts: 18 post the test part, 16 refuse it.
- Every post with a rule set in `lane/families.toml` has a row in `software-checks.toml`, and a test wants it. The row
  is "pass" when no rule found anything, and its text says in how many programs some blocks are not read.
- A status row may not list as missing what the data has.
- `state` in the site registry is a word that a person sets. It is for the support page ("prototype", the same word in
  the README, on the home page, on `status/` and on the page) and for a tool with a repository of its own.

**Why.** The page said "not checked" of posts that the lane had linted, and it lacked two lathe posts.

**Not decided here.** The three Tormach reports stay as they are, for an older post file. The new programs were not cut
on a machine. The rs274 read-back was not run again: its rows keep the older results and their source.

**Cost to change.** As in [995-refresh-reference.md](995-refresh-reference.md), then the lane and the rows again.
