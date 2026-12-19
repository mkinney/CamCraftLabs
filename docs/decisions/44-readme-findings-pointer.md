---
issue: 44
summary: "the README findings row names CamCraftLabs#34 as closed; the generated-rule completeness (140 rules: all have a `why`, 120 lack an `impact`, 122 lack suggestions) stays open with no issue tracking it yet, and where that work goes is the owner's or the maintainer's call; the remaining #44 Done-means item (the test-server run) stays with the owner in #167"
---

# CamCraftLabs#44 - the README findings row names the closed #34; where the rule-completeness work goes stays with the owner

**Decided.**
- The README findings row states "CamCraftLabs#34 (closed)" instead of "Open (CamCraftLabs#34)": #34 closed as completed on 2026-12-07, before the 140 generated rules were finished, so it tracks nothing that is still open.
- The completeness clause stays and now says no issue tracks the remaining work: of the 140 generated rules every one has a `why`, 120 lack an `impact` and 122 lack suggestions (counted from `rules/generated/spec/*.toml` on origin/main `2d30af5`, 2026-12-11).
- Where that remaining work goes - reopen #34, a new issue, or fold it into the generated-rule work such as CamCraftLabs#363 - is the owner's or the maintainer's call. This PR decides none of it; the finding stays open on CamCraftLabs#44.
- The PR refers to the issue (`Refs #44`) instead of closing it: the one remaining Done-means item of CamCraftLabs#44, the bot runs on a test server, is CamCraftLabs#167 (`needs-owner`) and needs the owner's Discord application, token, invite and the real run; no PR can carry it.

**Why.**
- The two audits of CamCraftLabs#44 (2026-12-10 on `5ee85ef` and 2026-12-11 on `b470dc6`) recorded the stale pointer; the counts above were re-verified on `2d30af5`, and no open issue mentions the completeness of `impact` or suggestions.
- Fixing the pointer is a factual correction of the README, in the same line of work as PR #143 and PR #149 (stale issue pointers in the README, `Refs #44`).
- The re-audit on `2d30af5` found no other gap: nine commands registered (`NOT_READY` empty), `cargo test -p discord-bot -p machinability` all pass (76 unit + 11 integration for discord-bot), the attachment-delete tests hold, the bot command table matches the current issue states, `cargo fmt --all --check` and `cargo clippy -p discord-bot -p machinability --all-targets -- -D warnings` are clean.

**Dropped.**
- Reopening #34 or opening a new issue for the completeness work: that is the owner's or the maintainer's call, and deciding it here would write an owner decision.
- Putting the counts (120, 122) in the README: they would go stale with every rule that gains a field; they stay in this file and in the issue comment.
- Touching the `/nclint` clean-room refusal wording: CamCraftLabs#44 says "wording to decide" and `44-discord-bot.md` leaves the wording to the maintainer; it stays open.
- Any change to `crates/discord-bot`: the re-audit found none.

**Cost to change.** None beyond this README row and the index row. When the owner opens an issue for the completeness work, the row points at it instead.
