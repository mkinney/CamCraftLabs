# Running the Discord bot on a test server

Status: **deployed on the bot host through CamCraft Bot; not yet tried from Discord** (tracked in
CamCraftLabs#167). The host rehearsal of the HTTP route below passed, and the hand-off route was
deployed and checked on the host on 2026-12-12; both records are on CamCraftLabs#167. The code
of both bots is merged; what is left is the owner's try-out in the test server: the checklist is
[discord-test-server-results.md](discord-test-server-results.md), the record is
[results/167-test-server-run.md](results/167-test-server-run.md). The test
server now takes the **gateway hand-off route** (owner's option A of 2026-12-11 on that
issue): the Labs commands run through the existing CamCraft Bot, and this program answers one
command per call with `discord-bot answer`. The HTTP route below stays documented for a later
public launch. A server joins the bot only with its owner's OK (CamCraftLabs#44, "Approval").
Use a test server of your own, never the CamCraft or SolidCraft community server, until that
server's owner says yes. Do not put the keys below in this repository, in an issue, in a log
or in a message.

## Two routes to a test server

- **Gateway hand-off (CamCraftLabs#167, the plan now).** The CamCraft Bot
  (`mkinney/camcraft-discord-bot`) is a gateway bot: it connects out to Discord, so there is
  no public URL, no tunnel and no second application. It registers the nine Labs commands next
  to its own, and for each one it downloads the attachment to a temporary folder, runs
  `discord-bot answer`, posts the reply and deletes the file in every case.
- **HTTP interactions endpoint (below, for a later public launch).** This program is the whole
  bot: an Interactions Endpoint URL on a host Discord can reach over HTTPS, a bot token for
  the command registration, and the application of the first steps below.

## The gateway hand-off route (CamCraftLabs#167)

On the host that runs CamCraft Bot:

1. Build this program from `main` with a checkout of this repository (the data and the rule
   sets are read from it): `cargo build --release -p discord-bot`, and build the STEP reader
   image the same way as below for `/machinability`.
2. Check the binary before the bot uses it: `discord-bot commands` prints the nine registered
   commands, and one call answers:

   ```sh
   echo '{"type":2,"data":{"name":"ncfact","options":[{"name":"control","value":"haas-ngc-mill"},{"name":"code","value":"G01"}]}}' \
     | target/release/discord-bot answer --root <this checkout>
   ```

   It prints the reply as JSON and exits 0; a bad or oversized input is a plain error on
   stderr with exit 2.
3. CamCraft Bot hands each of the nine commands to `discord-bot answer --root <checkout>`:
   one interaction as JSON on stdin — the command name, the options, and a `path` instead of
   an attachment on a file option — and the reply (text and flags) as JSON on stdout. For
   `/report` the input also carries `member.user.username`: it is the tester's handle in the
   row, and without it (and without `global_name`) the handle is `?`. The bot
   posts the reply and deletes the temporary file in every case; a Labs failure gives a short
   error reply and the bot keeps running.

`answer` runs the same command handlers as the HTTP route, with the same size limits
(CamCraftLabs#379: the size of a file is checked before it is read) and the same time limit
for a STEP part (CamCraftLabs#378). It has no signature, no rate limit, no queue, no
listener and no network: the input comes from the bot's own pipe, and the bot keeps its own
rate limits. It writes no file. CamCraft Bot registers the commands without the autocomplete
flag (the `answer` mode answers commands only), so the options are typed; the answers name the
valid values when one is wrong.

4. In CamCraft Bot's env file, set `LABS_BOT_BIN` to the built binary and `LABS_BOT_ROOT` to
   the checkout of this repository, then restart CamCraft Bot. Its log says "the nine Labs
   commands are registered (hand-off mode)", or says why they are off.
5. Try the nine commands with the checklist
   [discord-test-server-results.md](discord-test-server-results.md): it has the commands, what
   each answer should show, the small sample files, and the checks that no file is left.
6. Fill in the record of the run,
   [results/167-test-server-run.md](results/167-test-server-run.md), and post it on
   CamCraftLabs#167 in the form of step 7 of the HTTP route below, with the commit shas of both
   bots, and no host name, URL, ID or token in it. The `preflight` line and the "other host"
   refusal of that form are of the HTTP route only: leave them out.

## The HTTP route: the interactions endpoint (a later public launch)

### What you need

- A Discord account and a test server that you own.
- A computer that Discord can reach over HTTPS (a tunnel such as `cloudflared` is enough; any
  host with a certificate works). The bot speaks plain HTTP on `127.0.0.1:8787`; the tunnel
  or a reverse proxy gives it HTTPS.
- Rust (see `Cargo.toml` for the version) and a C compiler with `cmake` (for `rustls`).
- A clock that is set by the network (NTP): the bot refuses a request whose signed timestamp is
  more than 5 minutes from the host's clock (CamCraftLabs#378).
- For `/machinability`: Docker and the reader image, `docker build -t camcraftlabs-step-reader tools/step-reader`.

### Before you start: rehearse on the host

On the computer that will run the bot, run the whole set of commands once without Discord:

```sh
cargo run -p discord-bot -- rehearse --root .
```

It starts the real endpoint, downloader, job queue and follow-up on 127.0.0.1, with a fake
Discord CDN and a fake Discord API, and a signing key that exists only in that process. It
needs no account, key or token, and it sends nothing outside this computer. It prints a record
in the form of step 7: the preflight, the nine commands (`/machinability` uses the STEP reader
of this host, so start Docker first), the three refusals, and whether `$TMPDIR` is the same
before and after. If a line is wrong here, it will be wrong on Discord too: fix the host first.
The rehearsal does not replace the run below: Discord takes no part in it.

### Steps

1. In the Discord developer portal, create an application. Copy its **Application ID** and its
   **Public Key** (64 hex characters). The bot needs the public key only. It needs no bot
   token for the interactions endpoint.
2. Start the bot on your computer:

   ```sh
   DISCORD_PUBLIC_KEY=<the public key> cargo run -p discord-bot --release -- serve --root .
   ```

3. Make it reachable over HTTPS and check it from outside before Discord does:

   ```sh
   cargo run -p discord-bot -- preflight https://<your host>/interactions
   ```

   It must print two `ok:` lines (an unsigned ping and a wrongly signed ping, each refused with
   401). If it fails, the tunnel is down, the path is wrong, or another server answers. Then
   set the **Interactions Endpoint URL** of the application to `https://<your host>/interactions`.
   Discord sends a signed ping first; the bot answers it. If Discord still refuses the URL, the
   public key is wrong or the clock of the host is more than 5 minutes off.
4. Register the commands on your test server (guild commands appear at once). This is the one
   step that needs a **bot token** or a client-credentials token, and it is done by you, from
   your own shell, not by the bot:

   ```sh
   cargo run -p discord-bot -- commands > commands.json
   curl -X PUT -H "Authorization: Bot $DISCORD_BOT_TOKEN" -H "Content-Type: application/json" \
        --data @commands.json \
        "https://discord.com/api/v10/applications/<application id>/guilds/<guild id>/commands"
   ```

   The token stays in your shell and your secret store. Do not paste it anywhere else.
   `commands` stops with a list of problems instead of printing JSON that Discord would
   reject.
5. Invite the application to the test server with the `applications.commands` scope.
6. Try each command in the table of [the discord-bot page](tools/discord-bot.md) (for example `/ncfact control:haas-ngc-mill code:G01`,
   `/nclint` with a small `.nc` file, `/audit` with a `.camproj`, `/machinability` with a `.step`,
   and both forms of `/support`: `/support post:<post>` and `/support vendor:<vendor> model:<model>`,
   picking the vendor and model from the autocomplete list).
   `/machinability` and `/audit` answer "working" first. Then the result replaces it.
7. Record the run on CamCraftLabs#167 (the test-server item of CamCraftLabs#44; close #167 after
   the record, then #44 closes by hand): the date, the commands tried, what the answers were, and
   that no file stays on the host (`ls $TMPDIR` before and after). A record in this form is
   enough (no host name, URL, ID or token in it):

   ```text
   Test-server run, <date>, commit <sha>
   preflight: 2 ok lines | Discord accepted the endpoint URL: yes/no
   commands registered: 9 (/ncfact /formula /nclint /machinability /audit /support /helpwanted /report /ican-help)
   /<command> <options>: <what the answer said>, ephemeral yes/no   (one line per command)
   refusals: other host / too big / wrong kind: <answers>
   $TMPDIR before and after: same / differs
   ```

## What a good run shows

On both routes:

- Each command answers only to its caller (ephemeral) unless `post_to_channel` is set.
- A file that is too big and a file of the wrong kind each get a clear refusal.
- After the answers the host holds no copy of an attachment, and `docker ps -a` shows no
  container named `labs-bot-step-...`.

On the HTTP route only (the gateway route has no listener, no signature check and no download
of its own in `discord-bot answer`):

- A signed ping is accepted and an unsigned POST is refused (401).
- A file from another host gets a clear refusal, and none of the three refused files (other
  host, too big, wrong kind) is downloaded.
