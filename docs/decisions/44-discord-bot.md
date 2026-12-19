---
issue: 44
summary: "Discord bot: HTTP interactions endpoint with a signature check, commands only for merged tools, no download or deployment yet"
---

## CamCraftLabs#44 - Discord bot: interactions endpoint, first commands

**Decided.**
- A Rust crate `discord-bot` (library plus a local test server). It is an HTTP interactions endpoint only: `POST /interactions`, no gateway connection. The Ed25519 signature is checked before the body is read as anything; a missing or wrong signature is a 401.
- Commands that are offered (registered): `/ncfact`, `/formula`, `/nclint`, `/support`. Each calls the merged tool as a library (`ncfacts`, `formulas`, `nc-lint` with `findings`, the `data/support` files). `/helpwanted`, `/report`, `/ican-help`, `/machinability` and `/audit` are not in the registration JSON; if one is called anyway, the bot answers "not ready yet" and names what it waits for. A test fails when a registered command is on the not-ready list.
- `/support <post> [feature]` shows the tier by feature from the accepted report rows, the nc-lint software check (marked "not a tier") and a line that the help asks wait for CamCraftLabs#40. The issue says `<vendor> <model>`; the tier data is keyed by post (CamCraftLabs#39), so the argument is the post. *Later:* since `data/support/machines.toml` (CamCraftLabs#40) links each machine to its post and its capabilities to features, `/support` also takes the issue's `vendor` and `model` and answers for the machine (`cmd_machine.rs`); `post` stays as the second way in.
- Answers are ephemeral (flag 64) unless the caller sets `post_to_channel`. Every answer about a machine or a program ends with "Advice, not a guarantee; check your control's manual." Text is cut to Discord's 2000 characters at a line end, and says so. No mentions are parsed.
- Rate limits: 10 commands per user and 60 per server in any 60 seconds, in memory, with the clock passed in so tests control it.
- `/nclint`: the attachment is read in memory only, never written to disk. Limits: 200 000 bytes (checked from the size in the request and again on the bytes), UTF-8 text without NUL, and only `https://cdn.discordapp.com` or `https://media.discordapp.net` URLs are fetched (the host is compared whole, so `cdn.discordapp.com.evil.example` is refused). At most 5 findings are shown, most serious first, in the #34 Markdown form; the rest are counted.
- Clean room for `/nclint`: if the first 4096 characters contain `fusion`, `hsmworks` or `autodesk` (any case), the bot stops before linting and says it checks programs that CamCraft posted, that this one names another CAM product in its header, and that it did not keep it. The wording is a proposal for the maintainer to settle (the issue says "wording to decide"). The filter reads a header word only, and the file is dropped; no program of another product is stored, linted or quoted.
- The signature verifier uses `ed25519-dalek` 2 (default features off). The local server uses `tiny_http` 0.12. Both are new dependencies (see "Dropped").
- The bot holds no token and never calls Discord. `discord-bot commands` prints the registration JSON; `discord-bot serve` reads only the public key from `DISCORD_PUBLIC_KEY` and listens on 127.0.0.1 by default. Nothing is deployed and no application exists.

**Why.**
- The issue asks for an interactions endpoint so that the bot can run as a small function or service. A library function `App::handle(signature, timestamp, body, now)` can be tested with signed requests (the issue's test form) and can later sit behind any host; the local server only adapts HTTP to it. One test goes through a real socket.
- A command that waits for an unmerged tool must not be offered (the issue). Registering only the ready ones does this; the not-ready reply covers a command that was registered earlier.
- The tier rule exists in `support/supportlib.py`. Calling Python from the bot would need an interpreter on the host, so the 10-line rule is written again in Rust, and a test runs both on 210 row combinations and demands the same tier, so the two cannot drift.
- The Discord host check and the size limit keep the bot from being used to fetch other URLs or to read large files.

**Dropped.**
- The real attachment download. It needs an HTTPS client (for example `ureq` with TLS), which is a large dependency for a part that cannot be tested here without a Discord application. The `Fetch` trait is the seam; the local server's fetcher answers "attachment download is not set up on this server". Tests use a stub. This is left open on CamCraftLabs#44.
- A test that attachments are deleted after use. The bot never writes one, so there is nothing to delete; what the tests pin is that nothing is fetched for a bad host or size, and that the answer says the file was not kept. A test that watches the file system would be flaky with parallel tests. Left open on CamCraftLabs#44 for the reviewer to judge.
- Deferred answers ("working", then a follow-up) for long jobs: `/nclint` is fast. They come with the heavy commands (`/machinability`, `/audit`), which wait for their tools and a queue.
- A check of the timestamp age. Discord's own endpoint test sends signed requests; a replay check needs a clock policy that the host should decide.
- A gateway connection, a Cloudflare Worker build, or any hosted deployment (the issue asks for the interactions endpoint and a test server; deploying needs the owner's OK).
- `axum` or another async server: `tiny_http` is a few hundred lines and has no async runtime.
- `hex` and `sha2` crates: the 12-line hex decoder is in `verify.rs`.

**Cost to change.** The `Fetch` trait takes one implementation; the registration JSON and the not-ready table are in `registry.rs`. Moving to a serverless host means calling `App::handle` from its request handler. The Rust copy of the tier rule goes away if CamCraft adopts the tiers in its own code (the drift test then goes too).

## Fix round (review of PR #57)

- Merged with main. The not-ready texts now say "merged; not wired into the bot yet (CamCraftLabs#44)" for #40, #33 and #19 instead of "waits for". Wiring them in is a follow-up.
- `/support` shows one tier per feature. Main's support page also shows tiers by material (`tiers_by_material`); the bot does not yet. Follow-up.
- Tests added for the size check on the downloaded bytes, the NUL byte, the 2000 character cut, `allowed_mentions.parse == []` and the 60 per server limit.
- A call refused by the server limit no longer uses a user slot (`Limiter::would_allow`). Interactions without a user id share one `u?` bucket.
- The tier drift test fails when `CI` is set and python3 is missing.
- The "no facts for control" reply is now ephemeral, like the other error replies.
- Left as is: the other-CAM filter matches the bare word `fusion` in the first 4096 characters. The match rule goes to the maintainer with the wording.
