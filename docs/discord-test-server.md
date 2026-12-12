# Running the Discord bot on a test server

Status: **written; rehearsed on the host, not run on Discord** (tracked in CamCraftLabs#167,
`needs-owner`). The host rehearsal of 2026-12-10 passed; its record is on CamCraftLabs#167, and
the Discord run waits for the owner's application, token and invite (the owner's split of
2026-12-10 on that issue). It needs a Discord application and a server whose owner agrees
(CamCraftLabs#44, "Approval"). Use a test server of your own, never the CamCraft or
SolidCraft community server, until that server's owner says yes. Do not put the keys below in
this repository, in an issue, in a log or in a message.

## What you need

- A Discord account and a test server that you own.
- A computer that Discord can reach over HTTPS (a tunnel such as `cloudflared` is enough; any
  host with a certificate works). The bot speaks plain HTTP on `127.0.0.1:8787`; the tunnel
  or a reverse proxy gives it HTTPS.
- Rust (see `Cargo.toml` for the version) and a C compiler with `cmake` (for `rustls`).
- A clock that is set by the network (NTP): the bot refuses a request whose signed timestamp is
  more than 5 minutes from the host's clock (CamCraftLabs#378).
- For `/machinability`: Docker and the reader image, `docker build -t camcraftlabs-step-reader tools/step-reader`.

## Before you start: rehearse on the host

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

## Steps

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

- A signed ping is accepted and an unsigned POST is refused (401).
- Each command answers only to its caller (ephemeral) unless `post_to_channel` is set.
- A file from another host, a file that is too big and a file of the wrong kind each get a clear
  refusal and no download.
- After the answers the host holds no copy of an attachment, and `docker ps -a` shows no
  container named `labs-bot-step-...`.
