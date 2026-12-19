---
issue: 44
summary: "the /report row of the bot command table names CamCraftLabs#105 and CamCraftLabs#170 as closed (the owner's real 770MX report went through the path); the stale #171 pointers in the README open-limits row and the support-tiers docs stay with the owner after his close of #171; the remaining #44 Done-means item (the test-server run) stays with the owner in #167"
---

# CamCraftLabs#44 - the /report row of the command table names the completed real 770MX report; the closed #171 pointers stay with the owner

**Decided.**
- The `/report` row of the command table in `docs/tools/discord-bot.md` states "CamCraftLabs#105 (closed; the owner's real 770MX report went through this path, CamCraftLabs#170)" instead of "CamCraftLabs#105 (built; the owner's real 770MX report waits for the owner)": CamCraftLabs#105 closed as completed on 2026-12-10 (split into CamCraftLabs#169 and CamCraftLabs#170, both closed), and the owner's real 770MX report went through the `/report` path (CamCraftLabs#170 closed as completed; PR #215 "the owner's 770MX report through the /report path" merged 2026-12-10; the row in `data/support/support.toml` is the report of CamCraftLabs#107 sent again through `/report`, and the support page shows it).
- The pointers to CamCraftLabs#171 in the README "Open limits" row and in `docs/support-tiers.md` (three places) are stale in the same way - the owner closed #171 on 2026-12-12 - but this PR changes none of them: why #171 closed and where the second report is tracked after it is the owner's call, and the support-tiers docs would need a rewrite, not a pointer fix. The finding stays open on CamCraftLabs#44.
- The PR refers to the issue (`Refs #44`) instead of closing it: the one remaining Done-means item of CamCraftLabs#44, the bot runs on a test server, is CamCraftLabs#167, and its remaining steps need the owner: the m3 deploy waits for the owner's confirmation of the changed SSH host key (re-checked on 2026-12-12: the host still offers a different key and strict checking refuses it), and trying the commands needs a person with a Discord account. No PR can carry it.

**Why.**
- The re-audit of CamCraftLabs#44 on origin/main `3db90e0e` (2026-12-12) found the stale row and no other gap: nine commands registered (`NOT_READY` empty), `cargo test -p discord-bot` all pass (92 unit + 19 integration, including the signed-request tests of every command and the attachment-delete tests), `cargo fmt --all --check` and `cargo clippy -p discord-bot --all-targets -- -D warnings` are clean, the `answer` mode answers (the guide's example runs against current main), and the CamCraft Bot hand-off (mkinney/camcraft-discord-bot#2, merged 2026-12-12) matches the `answer` interface of main (the nine names, the option mirrors, the `member.user.username` of `/report`).
- Fixing the row is a factual correction of the command table the README links as the command list, in the same line of work as PR #393 (stale issue pointers, `Refs #44`), PR #143 and PR #149.

**Dropped.**
- Rewriting the `#171` pointers in the README "Open limits" row and `docs/support-tiers.md`: the owner closed #171 on 2026-12-12 (one second after merging its last PR, #470), and why it closed - the second report waits for the owner's machine, the work moves, or it stops - is not recorded; guessing in four places would write an owner decision. The finding goes to the owner instead.
- Any change to `crates/discord-bot` or its tests: the re-audit found none.
- Calling the Done means done, or closing the issue: the bot has not run on a test server.

**Cost to change.** None beyond the table row and the index row. When the owner says where the second report is tracked, the README and support-tiers rows point there instead.
