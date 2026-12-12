# discord-bot

[All tools](../../README.md#utilities)

An HTTP interactions endpoint for a Discord bot (no gateway connection). It checks Discord's request signature, answers only the caller (ephemeral) by default, limits each user and server, and holds no bot token. It is not deployed and no bot exists yet: it runs on this computer for tests. The steps for a test server (they need a Discord application and the server owner's OK) are in [docs/discord-test-server.md](../discord-test-server.md).

| Command | Does | Waits for | State |
|---|---|---|---|
| `/support <vendor> <model> [feature]` or `/support <post> [feature]` | For a machine (autocomplete from `data/support/machines.toml`): its type and post, each capability with the tier and material of its feature from the reports on this machine (a report on another machine of the same post gives it no tier, as on the support page), what the machine file cannot show, the stage and the open help asks of the machine and its post. For a post: the tier by feature and material, the nc-lint check (not a tier), the stage and the open help asks | CamCraftLabs#39 (closed), CamCraftLabs#40 (closed) | Ready |
| `/ncfact <control> <code>` | Cited facts for a G or M code (document and page), for every spelling that the data has (`G1` and `G01`) | ncfacts (CamCraftLabs#32, closed) | Ready |
| `/formula <name> ...` | Scallop height and stepover, chip thinning, rpm, feed, with the source | CamCraftLabs#20 (formulas crate merged, closed) | Ready |
| `/nclint <file> <control>` | Lints an attached program; findings in the CamCraftLabs#34 form; the file is not kept | nc-lint, CamCraftLabs#34 (form merged, closed) | Ready |
| `/helpwanted [type] [capability] [control]` | Open help asks that match, with the time each takes | CamCraftLabs#40 (closed) | Ready |
| `/report <post> <machine> <x> <y> <bore> <depth> [notes] [units]` | The four-number support test report: the tier the bands give, the four numbers, and the pre-filled report link | CamCraftLabs#105 (built; the owner's real 770MX report waits for the owner) | Ready |
| `/ican-help [control]` | A link to the "I can help" form, with the pick lists filled in | CamCraftLabs#40 (closed) | Ready |
| `/machinability <file>` | Score and findings for an attached STEP part (`.solidcraft` is not read yet); answers "working", then the result | CamCraftLabs#33 (closed) | Ready; needs the STEP reader container on the host |
| `/audit <file>` | Project review of an attached `.camproj`; answers "working", then the result | CamCraftLabs#19 (project checks merged, issue open) | Ready |

Attachments are downloaded only from Discord's own hosts (`cdn.discordapp.com`, `media.discordapp.net`, HTTPS, no redirects), held in memory, and dropped after the answer; the bot writes no file. Limits: 200 kB for `/nclint`, 10 MB for `/machinability`, 8 MiB for `/audit`. Heavy commands run on a queue of two workers with at most eight waiting jobs; a full queue answers "busy", and a job that waited more than 5 minutes is answered "try again" and not run. A STEP part is checked in a process of its own with 120 seconds for the reader and the analysis together; at the limit that process and the reader's container are killed, the user is told, and the worker takes the next job. A request whose signed timestamp is more than 5 minutes from the host's clock is refused with 401, so a captured request cannot be replayed later (keep the host's clock right). A command whose tool is not merged is not registered; if one is called anyway, the bot says "not ready yet" (the list is empty now).

```sh
cargo run -p discord-bot -- commands > commands.json            # the registration JSON, checked against Discord's limits (nothing is sent to Discord)
DISCORD_PUBLIC_KEY=<64 hex characters> cargo run -p discord-bot -- serve --root .   # 127.0.0.1:8787, POST /interactions
cargo run -p discord-bot -- preflight https://<host>/interactions   # the endpoint refuses unsigned and wrongly signed pings (401)
cargo run -p discord-bot -- rehearse --root .                       # every command over HTTP on 127.0.0.1, fake Discord servers, prints the run record
```

`commands` refuses to print a list that Discord would reject (name, description and choice lengths, at most 25 options and choices, required options first). `preflight` sends two pings that must be refused, as Discord does before it accepts an endpoint URL; it needs no key. `rehearse` runs the test-server steps on the host without Discord: the real endpoint, downloader, queue and follow-up, with a fake Discord CDN and API on 127.0.0.1 and a signing key that exists only in that process. It runs the preflight, a signed ping, one request per registered command (both forms of `/support`) and the three refusals, then prints the record in the form of the guide's step 7, with links shown as `<link>`. It stops with an error if a registered command has no request in it. It is a rehearsal, not the test-server run.

The `serve` command makes two kinds of outgoing HTTPS call: the attachment download and the follow-up edit of a "working" answer (`discord.com`, with the interaction token of that request, valid 15 minutes). It reads no other secret. `/machinability` runs the STEP reader as `docker run camcraftlabs-step-reader` (or the program named in `MACHINABILITY_READER`); see the [machinability](machinability.md) section.

Decisions: [docs/decisions/44-discord-bot.md](../decisions/44-discord-bot.md), [44-discord-bot-help-commands.md](../decisions/44-discord-bot-help-commands.md), [44-discord-bot-heavy-commands.md](../decisions/44-discord-bot-heavy-commands.md), [378-bot-replay-and-time-limit.md](../decisions/378-bot-replay-and-time-limit.md).
