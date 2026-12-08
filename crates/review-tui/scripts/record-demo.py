#!/usr/bin/env python3
"""Records the demo cast of review-tui over a card set (CamCraftLabs#31).

Runs the TUI in a pseudo-terminal, sends the demo keys - queue, card,
toolpath (`v`), diff (`d`), sign (`s`) with the words and the confirmation -
and writes an asciinema v2 cast. Play it with `asciinema play`; the last
lines are the dry-run log, including the exact `Maintainer:` line.

    record-demo.py <review-tui-binary> <cards-dir> <out.cast> [width height]

Nothing is posted: the TUI records dry runs only. Needs Python 3 only.
"""

import json
import os
import pty
import select
import struct
import sys
import time
import fcntl
import termios


def main() -> int:
    if len(sys.argv) < 4:
        print(__doc__, file=sys.stderr)
        return 2
    binary, cards, out = sys.argv[1], sys.argv[2], sys.argv[3]
    width = int(sys.argv[4]) if len(sys.argv) > 4 else 100
    height = int(sys.argv[5]) if len(sys.argv) > 5 else 30

    # The demo: (delay before, keys). Each step leaves time for a frame.
    steps = [
        (1.5, ""),            # the queue: class A first, then the oldest
        (1.0, "j"),           # down the queue
        (1.0, "k"),           # back up
        (1.0, "\r"),          # Enter: the card of the selected PR
        (2.5, ""),
        (0.8, "q"),           # back to the queue
        (1.0, "v"),           # the toolpath: before/after block plots
        (2.5, ""),
        (0.8, "q"),
        (1.0, "d"),           # the NC diff of the changed outputs
        (2.5, ""),
        (0.8, "q"),
        (1.0, "s"),           # sign: the words for the Maintainer line
        (1.0, "output byte-identical, ship it"),
        (1.0, "\r"),          # the confirmation shows the exact line
        (2.5, ""),
        (1.0, "y"),           # record the dry run; nothing is sent
        (1.5, ""),
        (1.0, "q"),           # quit; the dry-run log prints
    ]

    pid, fd = pty.fork()
    if pid == 0:
        os.environ["TERM"] = "xterm-256color"
        os.execv(binary, [binary, cards])
        os._exit(127)
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))

    events = []
    start = time.monotonic()
    deadline = start + steps[0][0]
    step = 0
    done = False
    while not done:
        now = time.monotonic()
        timeout = 0.05
        if step < len(steps):
            timeout = max(0.0, min(deadline, now + 0.05) - now)
        readable, _, _ = select.select([fd], [], [], timeout)
        if readable:
            try:
                data = os.read(fd, 65536)
            except OSError:
                data = b""
            if data:
                events.append((time.monotonic() - start, data.decode("utf-8", "replace")))
                continue
            # The pty gave nothing back: the child exited. Drain, then stop.
            try:
                while True:
                    r, _, _ = select.select([fd], [], [], 0.2)
                    if not r:
                        break
                    chunk = os.read(fd, 65536)
                    if not chunk:
                        break
                    events.append((time.monotonic() - start, chunk.decode("utf-8", "replace")))
            except OSError:
                pass
            done = True
            break
        try:
            wp, _ = os.waitpid(pid, os.WNOHANG)
            if wp == pid:
                done = True
                break
        except ChildProcessError:
            done = True
            break
        if step < len(steps) and time.monotonic() >= deadline:
            delay, keys = steps[step]
            step += 1
            if step < len(steps):
                deadline = time.monotonic() + steps[step][0]
            if keys:
                os.write(fd, keys.encode())
    try:
        os.close(fd)
    except OSError:
        pass

    header = {
        "version": 2,
        "width": width,
        "height": height,
        "timestamp": int(start),
        "title": "review-tui: the maintainer's merge decisions (dry run)",
        "env": {"SHELL": "/bin/sh", "TERM": "xterm-256color"},
    }
    lines = [json.dumps(header)]
    for t, text in events:
        if text:
            lines.append(json.dumps([round(t, 3), "o", text]))
    with open(out, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print(f"wrote {out}: {len(lines) - 1} output events over {events[-1][0]:.1f}s" if events else "wrote empty cast")
    return 0


if __name__ == "__main__":
    sys.exit(main())
