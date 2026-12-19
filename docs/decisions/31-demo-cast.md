---
issue: 31
summary: "Demo cast: asciinema v2 over the recorded set, recorded by a Python pseudo-terminal script, format checked in CI"
---

## CamCraftLabs#31 - the demo cast is asciinema v2, recorded by a Python pseudo-terminal script

**Decided.** The demo recording is `crates/review-tui/demo/review-tui.cast`, an asciinema v2 cast of the TUI over the recorded fixture set: queue (class A first) → card (`Enter`) → toolpath (`v`) → NC diff (`d`) → sign (`s`) with words → confirmation showing the exact `Maintainer:` line → `y` → quit, which prints the dry-run log. It is re-recorded with `crates/review-tui/scripts/record-demo.py`, which runs the TUI in a pseudo-terminal, sends the keys on a schedule and writes the cast; it needs Python 3 only. A Rust test parses the committed cast: v2 header, ordered output events, and the queue, the dry run and the `Maintainer:` line present in the captured output.

**Why.** The issue's Done means ends with "a demo recording (terminal cast) exists for the proposal", and the audit kept the issue open for it. asciinema v2 is the format the maintainer's toolchain plays (`asciinema play`); a committed cast plus its recorder keeps the demo verifiable without keeping a video. The recorder drives the real TUI binary over the real recorded cards, so what is shown is what the tool does, not a mock; nothing is posted, because the TUI records dry runs only.

**Dropped.** Installing asciinema or agg as a build dependency: the recorder is about eighty lines of Python against the pseudo-terminal and needs nothing beyond Python 3, and CI keeps its Rust-only test. Recording with `tmux` + `script`: the capture would need conversion to a timed cast anyway. Showing a live post in the cast: the tool has no live-post code in this repository by design (dry run only until the maintainer adopts it).

**Cost to change.** A new demo is a new key schedule in the recorder and a new committed cast; the format test must then accept the new file's markers. If the cast ever has to carry input events too, the recorder already knows when each key went in.
