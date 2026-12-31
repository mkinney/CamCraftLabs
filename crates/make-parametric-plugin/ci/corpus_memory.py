"""Keeps the corpus run (corpus_check.py) inside the memory of its machine (CamCraftLabs#1338).

On SolidCraft 0.74.0 the CI machine was shut down twice while the two largest designs ran side by
side, and the log named no cause. The guard says how much memory each SolidCraft has when the machine
has little left, and stops the largest: that design then fails with its reason, and the others and the
report go on. Free swap is room too: SolidCraft 0.78.0 needs about 13.5 GiB to rebuild SELENE-showcase,
0.77.0 needed 11.8 (CamCraftLabs#1605), so the CI job adds swap. It reads Linux's /proc, and does nothing
where there is none. Original code.
"""
import os
import signal
import threading

# Less free memory and swap than this together, in KiB, and the largest SolidCraft is stopped.
LEAST_FREE = 1536 * 1024
SECONDS = 0.5


def field(text, name):
    """The number of KiB that `name` has in a /proc file such as meminfo or status; None without it."""
    for line in text.splitlines():
        if line.startswith(name + ":"):
            return int(line.split()[1])
    return None


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:  # The process has ended.
        return ""


def children(parent, proc="/proc"):
    """The processes that `parent` started, as (KiB in RAM and swap, id), the largest first."""
    found = []
    for pid in filter(str.isdigit, os.listdir(proc)):
        status = read(os.path.join(proc, pid, "status"))
        if field(status, "PPid") == parent:
            # A line that is not there counts as nothing: a process that has ended has neither.
            size = (field(status, "VmRSS") or 0) + (field(status, "VmSwap") or 0)
            found.append((size, int(pid)))
    return sorted(found, reverse=True)


def look(parent, proc="/proc", kill=os.kill):
    """Stops the largest process of `parent` when the memory is nearly used up; what it did, or None."""
    meminfo = read(os.path.join(proc, "meminfo"))
    free, swap = field(meminfo, "MemAvailable"), field(meminfo, "SwapFree") or 0
    if free is None or free + swap >= LEAST_FREE:
        return None
    running = children(parent, proc)
    if not running:
        return None
    try:
        kill(running[0][1], signal.SIGKILL)
    except ProcessLookupError:
        return None
    sizes = ", ".join(f"{size // 1024} MiB" for size, _ in running)
    return f"MEMORY {(free + swap) // 1024} MiB free, SolidCraft has {sizes}: the largest one is stopped"


def guard():
    """Watches this process's SolidCrafts until the process ends. Returns a function that says the most
    memory, RAM and swap, that they had together so far."""
    if not os.path.isfile("/proc/meminfo"):
        return lambda: "not measured: no /proc here"
    most = [0]

    def watch():
        while not stop.wait(SECONDS):
            most[0] = max(most[0], sum(size for size, _ in children(os.getpid())))
            said = look(os.getpid())
            if said:
                print(said, flush=True)

    stop = threading.Event()
    threading.Thread(target=watch, daemon=True).start()
    return lambda: f"at most {most[0] // 1024} MiB of RAM and swap in all SolidCrafts together, seen each {SECONDS} s"
