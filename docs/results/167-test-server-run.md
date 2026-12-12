# CamCraftLabs#167 - Labs commands in the test server: owner results

The owner fills this in after the gateway hand-off route of `docs/discord-test-server.md`
("The gateway hand-off route") is deployed on the bot host and the nine commands are tried in
the test server. The same record also goes on CamCraftLabs#167 in the form of that guide's
step 7, without the `preflight` line and the "other host" refusal (HTTP route only).
No host name, URL, ID, token or personal name here.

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
