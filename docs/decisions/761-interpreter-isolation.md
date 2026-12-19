---
issue: 761
summary: "Pin interpreter setup and isolate execution; allowlist returned regular files"
---

## CamCraftLabs#761 - Interpreter lane boundaries

**Decided.** All three interpreter lanes build in a disposable setup container,
then commit a local image and start a separate runtime with no network, no
capabilities, no privilege escalation, and numeric user/group 65534. The setup
uses the Docker Official Debian trixie-20250811-slim multi-platform digest and
the Debian 20250815T000000Z snapshot. Direct package versions are explicit;
transitive versions are fixed by the snapshot. The GPL programs remain external
programs inside containers; no code is linked or vendored into our crates.
The trap removes both containers and their local image, including after failure.

**Why.** Programs from another repository need no setup privileges or network.
A fixed Debian archive and image make updates deliberate. Debian package
signatures remain required; only snapshot expiry checks are disabled. The
snapshot uses HTTP to bootstrap without installing a CA bundle first.

The host accepts only the outputs derived from its requested program list and
the rs274 version file. Archive members must be unique regular files; links,
unrequested paths, traversal, missing required outputs and preexisting output
files are refused. A member is limited to 256 MiB and an archive to 1 GiB.
Each Grbl program requires blocks plus a response or timeout marker; a timeout
may precede creation of the response file.
The postcheck harness removes blank and comment lines before passing the same
program list to its checker, interpreter lane and comparison.
Use a fresh output directory for each run. A refused stream may leave partial
files inside that directory; it is not a successful lane result.

**Dropped.** Continuing to run in the setup container leaves a larger boundary.
Relying on platform-specific tar extraction defaults does not express the host's
allowlist. A published interpreter image would require a separate publishing
and maintenance policy.

**Cost to change.** Updating interpreters requires updating the digest, snapshot
and direct package versions together, and running all three lanes. The snapshot
is older than current Debian: reproducibility does not imply current patches.
Docker/container-kernel isolation remains a prerequisite, not a claim that an
interpreter is safe. Archive extraction assumes the output directory is not
concurrently mutated by another local process.
