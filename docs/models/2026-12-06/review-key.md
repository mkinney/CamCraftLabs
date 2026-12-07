# Review test: answer key (scored findings)

The scored findings of the real reviews of 10 public PRs, written before any model ran, from the counted reviews and
pre-reviews posted on those PRs (the bracketed numbers are the GitHub comment or review ids on the PR). Our own
review notes on public PRs; no private text.

Classes for judging each model finding:
- `MATCH-<id>`: the same problem as a scored key item (at any severity; the severity the model gave is recorded).
- `VALID-EXTRA`: true and a fair point, or an unscored note of the real review.
- `FALSE-ALARM`: wrong, not supported by the diff, or against the rules or the issue.
- `TRIVIAL`: true but not worth a comment, or a repeat.

Key ids: B1.. = BLOCKER, S1.. = SHOULD-FIX, N1.. = NIT, in the order listed. Verdict convention: for CamCraft only a
BLOCKER asks for changes (SHOULD-FIX and NIT alone mean "clean"); for agent-swarm a SHOULD-FIX also means "not clean".
For camcraft-5251, 5252 and 5255 the "needs changes" verdict comes from the uncounted pre-review on that head (the
counted reviews on later heads were clean after the fixes); their findings are untagged in the source and are scored
as BLOCKER. swarm-308 B1 (conflicts with a later main) cannot be seen in the diff and is not scored.
Denominators: 6 BLOCKER, 6 SHOULD-FIX, 20 NIT.

## camcraft-5251

NeoTech/Camcraft#5251, reviewed head `a59e544c0d9927975146af5a28a4fe77d926a90b`. Expected verdict: needs changes.

- **B1**: BLOCKER | crates/app/src/operation/generate.rs:3926 | No test pins the Multi-Pass Turning `leave: *stock_to_leave`: the mutation `leave: 0.0` keeps all 6 `turning_od::*` tests and the `start_exit_shared` suite green, so a pick between `nose` and `nose + leave` (e.g. start/exit at Z -14, radius 6.9 with stock_to_leave 0.25) is silently taken and the entry feed cuts into the stock to leave; add a refusal case that asserts "stock to leave". [comment 7357010312]

## camcraft-5252

NeoTech/Camcraft#5252, reviewed head `6d873e06e83927850f8963fff807ea294bf46de3`. Expected verdict: needs changes.

- **B1**: BLOCKER (untagged in source) | crates/motion/tests/common/law_measure/engage.rs:106 | The pins miss a regression in the stock walk's over-limit snap: with that snap removed all 33 `kernel_laws` tests still pass, while a 75 deg side cut at a limit of 72.49999899999998831 deg then reads zero over-limit moves and misses L6 (the PR reads one and flags L6); also removing the full-width snap or restoring the old raw comparison passes all 33 tests. [comment 7357156225]

## camcraft-5255

NeoTech/Camcraft#5255, reviewed head `bf9d7c28ae3300b214f46dd679c243a6458547ad`. Expected verdict: needs changes.

- **B1**: BLOCKER (untagged) | crates/motion/src/machining2d/contour_run_pick.rs:80 | A centerline U with ends 5 mm apart and a 10 mm tool rejects the exact start as a swallowed end, because the offset test gives the other end a second claim on the same point (a valid pick is wrongly refused). [comment 7358940980]
- **B2**: BLOCKER (untagged) | crates/motion/src/machining2d/contour_run_pick.rs:93 | A valid source pick at Y = 999,999 mm fails because the 5 mm offset puts the cutter start at Y = 1,000,004 mm, outside the pick bounds, while the automatic path succeeds. [comment 7358940980]
- **B3**: BLOCKER (untagged) | crates/motion/src/machining2d/contour_run_pick.rs:82 | No named pin checks the refusal for two matching ends: all three named pins pass when that refusal is removed. [comment 7358940980]

## camcraft-5257

NeoTech/Camcraft#5257, reviewed head `b120ff534aa94c05472e7007d1e88685f80dd601`. Expected verdict: clean.

- No scored findings: a false-alarm test.

## camcraft-5259

NeoTech/Camcraft#5259, reviewed head `f3291e14f784810d0b4e968b3b1d0dc11752b61e`. Expected verdict: clean.

- No scored findings: a false-alarm test.

## camcraft-5526

NeoTech/Camcraft#5526, reviewed head `9a0434cf2954cd0e9d8a908e9d6eed4f75500476`. Expected verdict: needs changes.

- **B1**: BLOCKER | crates/app/src/operation/failure.rs:22 (review body says :21) | `GenFailure`, a new `#[derive(Component)]` schema component, is declared in `operation/failure.rs` instead of `crates/app/src/schema.rs` (code.md: other app modules declare no components); fix: move it to schema.rs and re-export it. [inline comment 4813927309, review 6206779176]
- **N1**: NIT | docs/decisions/4480-failed-state.md:22 | The decision file says "`still_current` of a background generation is unchanged", which is no longer true because the B3 fix makes `GenerateOperation::still_current` compare the failure record; remove that clause. [inline comment 4813927313]
- **N2**: NIT | crates/ui/src/egui_app/issues_card/rows.rs:113 (about rows.rs:178, outside the diff) | The doc comment of `Counts::failed` still says "blocked or post refused" although the new arm adds Failed operations to that count; name the three states. [inline comment 4813927318]
- **N3**: NIT | PR body, `Changelog:` line | The Changelog row "An operation whose generation fails now shows Failed" is wider than the change, because MCP `generate`, the CLI and Regenerate All write no failure record; name the single Generate. [review 6206779176 body]

## swarm-308

NeoTech/agent-swarm#308, reviewed head `be55860442089d31f095ad6fba78716aa4d87e4a`. Expected verdict: needs changes.

- **B1** (not scored: not visible in the diff): BLOCKER | (merge with origin/main 37672dd) | The PR does not merge with `origin/main` (after #333, #335, #339): conflicts in CHANGELOG.md, cli/src/console/mod.rs:243 and cli/src/console/model.rs:131 (main moved the status line into `status_line.rs`, so the suspension text must go through that model and the PR's "Feed current" text is gone on main), 24 snapshot files under cli/src/console/snapshots/ that main deleted, and docs/console.md; the CLI part must be rewritten and reviewed again. [7452587087]
- **S1**: SHOULD-FIX (maintainer decision) | worker/src/gate.ts:260, worker/src/login_desk.ts:203 | #303 gives the decision "may a confirmed loss of access still revoke without a command" to the maintainer by name; the PR takes "suspend" ("To decide" 1), and the leak check (gate.ts:260) and the refresh revoke (login_desk.ts:203) still revoke with no command ("To decide" 3); this is an auth change, so do not merge before the maintainer answers "To decide" 1 and 3. [7452587087]
- **S2**: SHOULD-FIX | worker/src/token_table.ts:150 | Suspended sessions stay `live` and count against the 8-token limit until 30 idle days or a revoke (a refused request does not move the last-use time); record this cost in docs/decisions/303-suspend-not-revoke.md and let the maintainer confirm it ("To decide" 2). [7452587087]
- **N1**: NIT | PR body | The body says console_suspend.test.mjs has 15 tests; the file has 18. [7452587087]
- **N2**: NIT | worker/src (ConsoleSuspensions.prune) | `prune()` runs only when a new session starts, so rows of revoked tokens stay until then (storage only, no wrong behaviour). [7452587087]
- **N3**: NIT | worker/src/console_sessions.ts:186-189 | `await unseal(...)` comes before the `github === null` suspend with no token check after it, so a revoke in that window gives one `console_suspend` entry after the `token_revoke` entry. [7441276995]
- **N4**: NIT | docs/console.md / worker/src/token_table.ts:151-157 | No CLI command for the self-revoke of a console session; the `token_limit` hint says a token can revoke itself but the user must use curl or ask an admin (follow-up). [7441276995]
- **N5**: NIT | docs/admin-guide.md:509-510, docs/console.md:29-30, docs/permissions.md:311-312, docs/protocol.md:872 | Changed doc lines are not wrapped again (cosmetic). [7441276995]

## swarm-335

NeoTech/agent-swarm#335, reviewed head `c16e9c178c82633cd8fc2a36944159955e04a890`. Expected verdict: needs changes.

- **S1**: SHOULD-FIX | cli/src/agent/session.rs:70, cli/src/agent/signals.rs:27-28 | A session survives a SIGKILL, a crash or a SIGHUP of the loop: the session runs in its own process group (`process_group(0)`) and only SIGTERM/SIGINT are caught, so under launchd (which signals only the job's process group) or a closed terminal the old session keeps running and a restarted loop starts a second session in the same clone; record the group id and end a left group at start, and catch SIGHUP. [7448294236 S1]
- **S2**: SHOULD-FIX | cli/src/agent/round.rs:101 | The diagnostics of `coor preflight` are discarded (stderr goes to /dev/null), so a failed preflight logs only `preflight error (exit Some(2))` without the reason (AGENTS.md: log diagnostics, never hide them). [7448294236 S2]
- **S3**: SHOULD-FIX | cli/src/agent/holds.rs:173 | A broadcast stop word with a free word after it (`FREEZE now`, `HOLD everything`) is parsed as a scope for a different agent and ignored with an empty reason and no log line, so the loop continues while the sender thinks the fleet is frozen (Prime Directive: correct or visibly refuse). [7448294236 S3]
- **N1**: NIT | cli/tests/common/agent_run.rs:20 | The fake tool writes the full inherited environment (`env | sort`) to a file, so call files can hold real developer secrets such as GH_TOKEN and a killed test run leaves them in the temp folder; clear the environment or record only needed variables. [7448294236 N1]
- **N2**: NIT | cli/src/agent/signals.rs:67 | `end_rest` sends `kill -- -<pid>` after `try_wait` reaped the leader, so the process-group id can be reused before the TERM/KILL (very unlikely). [7448294236 N2]
- **N3**: NIT | docs/agent.md:178 | The docs say a missing login is refused, but only codex has a login file check; claude, grok and agy only check that the folder exists. [7448294236 N3]
- **N4**: NIT | cli/src/tool_session.rs:28 | The claude deny list does not stop much because the allow list has `Bash(find:*)`, `Bash(python3:*)`, `Bash(node:*)` etc., each of which can run any command; say in the decision record that DENY is not a security control. [7448294236 N4]

## swarm-339

NeoTech/agent-swarm#339, reviewed head `0a0ec63474c1b203892fcbfcd390b1bf21b1b96b`. Expected verdict: needs changes.

- **S1**: SHOULD-FIX | CHANGELOG.md | The PR adds no CHANGELOG entry although it adds a new user command (`coor agent service install|check|remove`, `--all`, `--dry-run`, refusals, linger note); #329 and #330 each added one; add one entry under `## Unreleased` that refers to #331. [7449114368]
- **N1**: NIT | cli/src/agent/service.rs:266-273 and cli/src/agent/service_ctl.rs:242-263 | A partial install is not visible later: if the new text is written and then `daemon-reload` or launchd `bootout` fails, the next `install` says "nothing to change" and `check` says "no drift" while the running service uses the old text. [7449114368]
- **N2**: NIT | cli/src/agent/service.rs | The file has exactly 400 lines, so the next change goes past the limit; move the file helpers or the Windows test out. [7449114368]
- **N3**: NIT | cli/src/agent/service_ctl.rs:196-201 | The launchd `state` parse (first line that starts with `state = ` in `launchctl print`) is not checked against real `launchctl print` output; confirm on a real Mac. [7449114368]
- **N4**: NIT | (PR body / #331 "Done means") | "A reboot starts the agent again" was not exercised although `Fixes #331` closes the issue; record a reboot check during the #328 run. [7449114368]
- **N5**: NIT | docs/agent.md:262-266 | The "Refusals" bullet has a line break in the middle of a phrase, and `### Windows` is now under `## coor agent service` although it is about all of `coor agent` (should be `## Windows`). [7449114368]
- **N6**: NIT (pre-existing, outside the diff) | cli/tests/agent_run_stop.rs:201-208 | The `hanging` helper waits only for the `grandchild` file to exist, so a read in the window before the pid is written gives "" and the test can fail on a race; file a separate issue. [7449114368]

## swarm-340

NeoTech/agent-swarm#340, reviewed head `1cd957330f9c9382be77f5d028a9add6831632f2`. Expected verdict: clean.

- **N1**: NIT | cli/src/join.rs:153 and cli/src/join.rs:107 | On a 404 from a private repository the line says "so no coor broker yet" and gives `coor join <owner/repo> --worker-url <https-url>` as the first step, which fails at sign-in for a private repository (the correct step is `coor login --private-repo`); a shorter text that points private users to the link would help. Optional. [7452750487]
- **N2**: NIT | README.md:38 | The reflowed paragraph has one long line while the other lines wrap at about 76 characters (cosmetic; markdownlint accepts it). [7452750487]
