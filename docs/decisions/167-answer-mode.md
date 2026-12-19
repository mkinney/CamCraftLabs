---
issue: 167
summary: "the gateway hand-off: `discord-bot answer` runs one command per process (the interaction as JSON on stdin, the reply as JSON on stdout) through the same dispatch as the HTTP path, with the same size limits and the same STEP time limit (#379, #378); local files only, no signature, no rate limit, no queue, no listener; CamCraft Bot registers the nine commands without the autocomplete flag"
---

# CamCraftLabs#167 - the gateway hand-off: `discord-bot answer`, one command per process

**Decided.**
- The Labs commands run on the test server through the existing CamCraft Bot (the owner's option A of 2026-12-11 on CamCraftLabs#167): `discord-bot answer [--root <checkout>]` reads one interaction as JSON on stdin — type 2, the command name, the options, and a `path` instead of an attachment on a file option — and prints the reply as JSON on stdout (the same response shape as the HTTP path: type 4, the content, the ephemeral flag). There is no network listener in this mode, no signature, no queue and no follow-up.
- Both routes go through one dispatch (`App::dispatch`), so a command cannot answer differently on one route than on the other, and the same handlers run. The heavy commands (`/machinability`, `/audit`) run at once in the `answer` mode and through the queue and the follow-up on the HTTP route; both use the same per-command size limits and the same 120 s process time limit for a STEP part (CamCraftLabs#378), and a panic in a tool gives the answer of the queued job's panic guard.
- A local file is read safely: only a plain file (a pipe, a device or a directory is refused, so nothing that could hold the process is ever read), the size is checked before the read (CamCraftLabs#379), and the read is capped. The input on stdin is capped at the same 1 MiB as the HTTP request body. A bad or oversized input is a plain error on stderr with exit 2; a refusal of a command (no file, a file that is too large, the wrong kind, an unknown value) is the same reply as on the HTTP path.
- CamCraft Bot registers the nine commands next to its own without the autocomplete flag (the `answer` mode answers commands only, not autocomplete interactions), downloads an attachment to a temporary folder, runs `answer`, posts the reply and deletes the file in every case; a Labs failure gives a short error reply and CamCraft Bot keeps running. That side is its own PR in `mkinney/camcraft-discord-bot`.

**Why.**
- Option A (owner, 2026-12-11): CamCraft Bot is a gateway bot that connects out to Discord, so the hand-off needs no public URL, no tunnel and no second application. Setting an Interactions Endpoint URL on that application would send all of its slash commands to the Labs bot and break CamCraft Bot.
- The issue's Done means asks for the same handlers and the same size and time limits as the HTTP path (CamCraftLabs#379, #378). One dispatch and the shared `attach` and `part_check` code make that structural, and the tests pin it: every command of the rehearsal plan (`rehearse_plan::plan`, so exactly the registered set) gives the same reply through `answer` as through the HTTP path, the heavy ones compared with the result the follow-up sends.
- No rate limit in this mode: the limiter is per-process memory (the memory-only rule of CamCraftLabs#44) and a new process starts empty at every call, so it would be code without effect. CamCraft Bot keeps its own rate limits (its env file), and the HTTP path keeps the limiter for the later public launch.
- No signature: the input comes from the caller's own pipe — CamCraft Bot on the bot's host — not from Discord. An app loaded without a public key refuses every HTTP request with 401, so an `answer`-mode app cannot serve the endpoint by accident.
- The fetcher of the `answer` mode is a failing stub: this mode reads local files only and never fetches from Discord. The attachment download with Discord's host check stays on the HTTP route, and the temporary download and its deletion in every case are CamCraft Bot's.

**Dropped.**
- A second Discord application with a public URL (the plan before 2026-12-11): the owner chose option A; it needs a tunnel and a second application, and it collides with CamCraft Bot on the same commands.
- Autocomplete in the hand-off (type 4 interactions): the issue's input contract is the command name, the options and the file paths. CamCraft Bot registers the commands without the autocomplete flag, and a wrong value gets an answer that names the valid ones (as `nc-lint` lists the controls with rules). A later autocomplete would be one type-4 branch in `App::answer` plus the flag at registration.
- A durable rate-limit store across `answer` calls: it breaks the memory-only rule of CamCraftLabs#44, and CamCraft Bot's own limits cover the test server.
- A URL source in the `answer` mode: the bot's temp-file contract (download, delete in every case) is clearer with local paths only, and URL fetching stays the HTTP route's, with Discord's host check.
- Reusing `serve` with a local HTTP caller: it adds a listener and signature handling the hand-off does not need; one subprocess per command with JSON on stdin and stdout is what CamCraft Bot runs.

**Cost to change.**
- Adding autocomplete to the hand-off: a type-4 branch in `App::answer` with its own input checks; CamCraft Bot adds the flag back at registration. The command handlers do not change.
- Changing the input contract: `answer::parse` holds the checks, the guide documents the shape, and CamCraft Bot builds the input; the two change together.
- Rate limiting the hand-off would need a store across processes (or the limit in CamCraft Bot); the in-memory `limit::Limiter` API stays as it is for the HTTP route.
