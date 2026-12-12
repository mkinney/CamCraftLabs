# Discord test server: owner results (CamCraftLabs#44)

Status: **not run yet.** The owner fills this in after trying the nine Labs commands on the
test server through CamCraft Bot. CamCraftLabs#44 closes before this run: the owner tests from the closed
list, and reopens it with the answer if a command fails. The setup is in
[discord-test-server.md](discord-test-server.md), "The gateway hand-off route". This file is the
checklist: what to send and what each answer should show. The record that goes on
CamCraftLabs#167 is [results/167-test-server-run.md](results/167-test-server-run.md). Write no
host name, URL, ID or token in either.

Date: ______ · CamCraftLabs commit: ______ · CamCraft Bot commit: ______

## The nine commands

CamCraft Bot allows 6 commands per person per minute by default (`RATE_PER_MIN`), so pause
between them. The options are typed: this route has no autocomplete. Each answer is visible
only to you unless you set `post_to_channel`.

| # | Command | The answer should show | Result |
|---|---|---|---|
| 1 | `/ncfact control:haas-ngc-mill code:G01` | Verified facts, each with its document and page | |
| 2 | `/formula rpm surface_speed:200 diameter:10` | 6366.1977 rev/min and the source | |
| 3 | `/nclint control:haas-ngc-mill` with `prog.nc` (below) | 1 finding, and that the file was not kept | |
| 4 | `/machinability` with `data/machinability/parts/thin_wall.step` | A score from 60 to 95 and 1 thin-wall finding (`data/machinability/expected.json`) | |
| 5 | `/audit` with `job.camproj` (below) | 2 findings | |
| 6 | `/support vendor:Tormach model:Tormach 770MX` | The machine, its post (Tormach PathPilot) and the tier of each capability that has a test | |
| 7 | `/helpwanted` | The open help asks, with the time each takes | |
| 8 | `/report post:Tormach PathPilot machine:Tormach 770MX x:1.251 y:0.757 bore:0.371 depth:0.099` | Width Y out of band, "The bands propose Silver", and a filled-in link (do not send the form: these are sample numbers) | |
| 9 | `/ican-help control:Haas` | A link to the "I can help" form, with the control filled in | |

## Refusals and files

| # | Check | Should be | Result |
|---|---|---|---|
| 10 | `/audit` with a `.txt` file | Refused: it reads `.camproj` files only | |
| 11 | `/nclint` with a file over 200 kB | Refused: the file is too large | |
| 12 | On the bot's host, after the last answer: the temporary folder | No folder named `labs-bot-...` | |
| 13 | On the bot's host: `docker ps -a` | No container named `labs-bot-step-...` | |

Notes: ______

## The two small files

They are the samples of `discord-bot rehearse`. Save each one as a plain text file.

`prog.nc`:

```text
%
O0001
G90 G54
G01 X10 Y5. F100.
M30
%
```

`job.camproj`:

```json
{"entities":[
  {"kind":"tool","name":"T1","tool":{"kind":"flat","diameter":6.0,"flute_len":10.0,"number":1,"rpm":8000.0,"feed":1000.0,"plunge_feed":300.0,"flutes":3}},
  {"kind":"operation","name":"pocket1","operation":{"tool":"T1","params":{"pocket":{"stepdown":20.0}}}}]}
```
