# CamCraftLabs#167 - Labs commands in the test server: owner results

Status: **deployed on the bot host, not yet tried in Discord.**

The owner fills in the tables under "The run in the test server" after trying the nine commands
there, by the gateway hand-off route of `docs/discord-test-server.md`. The same record also goes
on CamCraftLabs#167 (a comment, also if the issue is closed) in the form of that guide's step 7,
without the `preflight` line and the "other host" refusal (HTTP route only).
No host name, URL, ID, token or personal name here.

## The deploy (2026-12-12)

Copied from the
[deploy report on CamCraftLabs#167](https://github.com/mkinney/CamCraftLabs/issues/167#issuecomment-7657338405).
An agent did this deploy and called the binary directly on the host. No command was sent from Discord.

| Field | Value |
|---|---|
| CamCraftLabs commit | `3db90e0e` |
| camcraft-discord-bot commit | `fe3ee61` |
| STEP reader image built from `tools/step-reader` | yes |
| CamCraft Bot restarted, nine Labs commands synced | yes |

What `discord-bot answer` said on the host, to compare with the answers in Discord:

| Command | Answer on the host |
|---|---|
| `/ncfact control:haas-ngc-mill code:G01` | 26 verified facts |
| `/formula rpm surface_speed:200 diameter:10` | 6366.1977 rev/min |
| `/nclint` with the rehearsal's `prog.nc`, `control:haas-ngc-mill` | 1 finding |
| `/machinability` with `thin_wall.step` | score 92 (easy), 1 setup: top, 1 finding |
| `/audit` with the rehearsal's `job.camproj` | 2 findings |
| `/support post:Haas` | Haas post, support tier by feature |
| `/support model:Tormach 770MX` | Tormach 770MX (Tormach, mill (VMC)) |
| `/helpwanted` | 105 open help asks |
| `/report` with the rehearsal's values | LABS-TP1 support test report, inch program |
| `/ican-help control:Haas` | a link to offer help |
| `/audit` with a wrong file kind | refused: attach a `.camproj` file |
| A file of 200001 bytes | refused: the limit is 200000 |

After a later deploy from a newer `main`, the counts can differ: the rules and the data grow.

## The run in the test server (owner)

| Field | Value |
|---|---|
| Date | |
| CamCraftLabs commit (the `discord-bot` binary and the checkout it reads) | |
| camcraft-discord-bot commit | |
| STEP reader image built from `tools/step-reader` | yes / no |
| `discord-bot commands` prints nine commands | yes / no |
| CamCraft Bot restarted and its own commands still answer | yes / no |

| Command tried | What the answer said | Ephemeral |
|---|---|---|
| `/ncfact control:haas-ngc-mill code:G01` | | |
| `/formula rpm surface_speed:200 diameter:10` | | |
| `/nclint` with a small `.nc` file | | |
| `/machinability` with a `.step` file | | |
| `/audit` with a `.camproj` file | | |
| `/support post:<post>` | | |
| `/support model:<model>` | | |
| `/helpwanted` | | |
| `/report` (any test values) | | |
| `/ican-help control:<control>` | | |

| Check | Result |
|---|---|
| Too big file: short error reply, CamCraft Bot keeps running | |
| Wrong file kind (for example a `.txt` to `/audit`): short error reply | |
| No attachment left on the bot host after the replies (temporary folder before and after) | same / differs |
| Record posted on CamCraftLabs#167 | link: |
