---
issue: 167
summary: "Discord test-server run: the host side (release build, STEP reader image, preflight, `discord-bot rehearse` record posted on the issue) is done; the Discord side (application, endpoint URL, command registration, invite, the real run and its record) stays with the owner; the guide's status becomes \"rehearsed on the host, not run on Discord\"; the issue stays open and is closed by hand after the owner's record"
---

# CamCraftLabs#167 - the test-server run: the host side is done, the Discord side waits for the owner

**Decided.**
- The host side of CamCraftLabs#167 - the part the owner's split of 2026-12-10 gives the agent (host setup, preflight, the test record) - is done at commit 412b537. On the host: the `discord-bot` release build, the STEP reader image of the guide (`docker build -t camcraftlabs-step-reader tools/step-reader`), and `discord-bot commands` printing the nine registered commands within Discord's limits.
- The preflight passes twice over: the rehearsal runs it against the endpoint it starts itself, and the guide's own `preflight` command against a `serve` running on 127.0.0.1 prints the two `ok:` lines (an unsigned ping and a wrongly signed ping, each refused with 401).
- The rehearsal (`discord-bot rehearse --root .`) runs the preflight, a signed ping, every registered command (both forms of `/support`; `/machinability` through the real Docker STEP reader), the three refusals and the `$TMPDIR` before/after check, and prints the record in the form of guide step 7. The record is posted on CamCraftLabs#167, with no host name, URL, ID or token in it.
- The guide's status line changes from "written, not run" to "written; rehearsed on the host, not run on Discord", and names the record on CamCraftLabs#167.
- The Discord side stays with the owner, as the owner's split says: the application and its public key, the Interactions Endpoint URL, the guild command registration with the bot token, the invite, trying each command on Discord, and the record of that real run. CamCraftLabs#167 stays open (`needs-owner`) and closes by hand after that record (guide step 7); this PR refers to the issue (`Refs #167`) instead of closing it.

**Why.**
- The Done means of #167 is "the bot runs on a test server with every command whose tool is merged, and the record is on this issue". Running on a test server needs a Discord application, a bot token and an invite - the owner's account and the owner's server. The owner's split of 2026-12-10 on the issue keeps exactly those three with the owner and gives the host setup, the preflight and the record to the agent; this PR is that part, complete.
- The guide itself says the rehearsal "does not replace the run below: Discord takes no part in it", so the rehearsal record is evidence of the host side only. It is posted as such, and the issue keeps its `needs-owner` label.
- The issue's ordering note is met: #166 merged (PR #156) before the rehearsal, so the registered commands include the `/support` machine form, and the rehearsal sends both forms.
- Every command whose tool is merged answers: `NOT_READY` is empty, `registered_commands_are_all_handled_and_none_is_unready` passes, and the rehearsal test `the_rehearsal_runs_every_command_and_leaves_no_file` runs on CI with `cargo test --all`.

**Dropped.**
- Calling the Done means done, or closing the issue: the bot has not run on a test server. Only the owner's Discord run can do that, and the owner keeps it.
- Rewording the guide's "a C compiler with `cmake`" prerequisite: the build on this host needed no `cmake` (`aws-lc-sys` 0.47 prefers its `cc` builder and falls back to `cmake` only when that fails), but this was checked on one macOS host; the line stays until a Linux host shows the same.
- Committing the record to the repository: guide step 7 puts the record on the issue, and its form holds no host name, URL, ID or token, so the repository keeps nothing new here.
- A CI job that runs the rehearsal with the real Docker reader: `cargo test --all` runs `tests/rehearse.rs` (the same rehearsal with the shell reader stand-in of `tests/attachments.rs`) and `tests/preflight.rs`; the reader itself is built and tested in CI's `machinability-step` job. The host run adds the real container, which needs a host with Docker, as the guide says.

**Cost to change.** No code changes with this PR. After the owner's Discord run, the record on CamCraftLabs#167 and the status line of the guide are the only places that change. If the command set changes before that run, the rehearsal runs again (`discord-bot rehearse --root .`) and a new record goes on the issue; the guide and this file do not change.
