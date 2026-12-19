---
issue: 378
summary: "Discord bot: a request whose signed timestamp is more than 5 minutes from the host's clock is a 401 before its body is parsed; a STEP part is checked in a process of its own (`discord-bot check-part`, reader and analysis) that is killed with its container after 120 s; a job that waited more than 5 minutes is answered and not run"
---

## CamCraftLabs#378 - Discord bot: a replay window and a hard time limit on a STEP check

**Decided.**
- **Replay window (audit S4).** After the signature check and before the body is parsed, the signed timestamp is compared with the host's clock. More than 300 seconds apart, in either direction, or not a plain number: 401. The issue asks for "a few minutes"; 5 is `verify::MAX_SKEW`.
- **Time limit (audit S5).** One STEP part gets 120 seconds (`part_check::LIMIT`) for the reader and the analysis together. The check runs in a process of its own: the bot starts its own program again (`discord-bot check-part <name>`, the STEP bytes on stdin, the answer on stdout) in a new process group. At the limit the whole group is killed and the reader's container is removed with `docker rm -f <name>`; that command has a limit of 15 seconds. The user gets a normal answer and the worker takes the next job.
- **The container has a name.** `machinability::reader` passes `MACHINABILITY_CONTAINER`, when it is set, to `docker run --name`. The bot sets a new name for each part.
- **Queue wait.** A job that waited more than 5 minutes (`jobs::MAX_WAIT`) is answered "try again" and not run. It applies to `/audit` too, because both commands share the queue.
- This replaces the "no time limit per job" item under "Dropped" in [44-discord-bot-heavy-commands.md](44-discord-bot-heavy-commands.md).

**Why.**
- Killing `docker run` does not stop its container: the client is only attached to it. So the removal needs a name that the bot knows. `tests/part_container.rs` shows it with a real container.
- A limit on the reader alone would leave a hole. The analysis after it casts rays against the mesh that the reader gives, so a part that reads quickly can still hold the worker for a long time, and Rust cannot stop a thread from outside. A process can be stopped, and a crash in it does not reach the bot.
- The numbers fit the 15 minutes that an interaction token is valid: at most 5 minutes of waiting when a job starts, 20 seconds for the download, 120 + 15 for the check, 20 for the answer. A job that waited too long gets its answer when a worker is free.

**Dropped.**
- A list of requests already seen, to refuse a replay inside the 5 minutes too. The issue asks for the window only. Inside it a replay needs a captured request, repeats the same command, and counts against the same rate limits.
- A limit on the size of the mesh in place of the process. No size is both large enough for real parts and small enough for a mesh made to be slow.
- Memory and CPU limits on the container and the process. The issue is about time; a host that wants them can set them for the service.

**Cost to change.** The three times are constants. If the bot is killed while a part is being checked, that check and its container run on without a limit; `docker ps --filter name=labs-bot-step` finds them. A host without Docker (`MACHINABILITY_READER`) needs no removal: the reader is in the process group. On a host that is not Unix only the process itself is killed, not a reader program that it started; the container is removed there too.
