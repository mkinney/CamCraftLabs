"""Pilot driver: runs `nc-lint lint` and `nc-lint readback` over the files of
pilot/targets.tsv and writes pilot/results/. Standard library only.

usage: python3 -I pilot/run-pilot.py <camcraft-checkout> <rs274-output.txt> [<targets.tsv> <results-dir>]

The optional pair runs another target list (for example
pilot/controls/targets.tsv) and writes its results to another directory.

<rs274-output.txt> is the text that pilot/rs274-readback.sh collects: for each
file a line `=== <path>` and then the rs274 output for it.
"""
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
BIN = os.path.join(ROOT, "target", "release", "nc-lint")


def targets(path):
    with open(path) as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            path, rules, note = line.rstrip("\n").split("\t")
            yield path, rules, note


def split_canon(text):
    out, cur = {}, None
    for line in text.splitlines(keepends=True):
        if line.startswith("=== "):
            cur = line[4:].strip()
            out[cur] = []
        elif cur is not None:
            out[cur].append(line)
    return {k: "".join(v) for k, v in out.items()}


def run(args):
    t = time.perf_counter()
    p = subprocess.run([BIN] + args, capture_output=True, text=True)
    return p.stdout + p.stderr, (time.perf_counter() - t) * 1000.0


def main():
    src, canon_file = sys.argv[1], sys.argv[2]
    tsv = sys.argv[3] if len(sys.argv) > 3 else os.path.join(HERE, "targets.tsv")
    res = sys.argv[4] if len(sys.argv) > 4 else os.path.join(HERE, "results")
    canon = split_canon(open(canon_file).read())
    cdir = os.path.join(ROOT, "scratch", "canon")
    os.makedirs(res, exist_ok=True)
    lint_out, rb_out, times = [], [], []
    for path, rules, _ in targets(tsv):
        nc = os.path.join(src, path)
        ms_lint = 0.0
        if rules != "-":
            o, ms_lint = run(["lint", "--rules", os.path.join(ROOT, "rules", "generated", rules + ".toml"), nc])
            lint_out.append(o.replace(src + "/", ""))
        cpath = os.path.join(cdir, path + ".canon")
        os.makedirs(os.path.dirname(cpath), exist_ok=True)
        with open(cpath, "w") as f:
            f.write(canon.get(path, ""))
        o, ms_rb = run(["readback", "--noise", os.path.join(HERE, "rs274-noise.toml"), nc, cpath])
        rb_out.append(o.replace(src + "/", ""))
        times.append(f"{path}\t{ms_lint:.1f}\t{ms_rb:.1f}")
    # nc-lint prints nothing for a clean file, so a clean run would leave an
    # empty file; the header line says how many files were linted.
    findings = sum(1 for o in lint_out for line in o.splitlines() if line.strip())
    with open(os.path.join(res, "lint.txt"), "w") as f:
        f.write(f"# nc-lint lint: {findings} findings on {len(lint_out)} files"
                " (a clean file prints nothing)\n")
        f.write("".join(lint_out))
    with open(os.path.join(res, "readback.txt"), "w") as f:
        f.write("".join(rb_out))
    with open(os.path.join(res, "timing.tsv"), "w") as f:
        f.write("# path\tlint ms\treadback ms (nc-lint only, excl. rs274)\n" + "\n".join(times) + "\n")
    rs = canon.get("TIMING", "")
    with open(os.path.join(res, "rs274-ms.txt"), "w") as f:
        f.write(rs)


if __name__ == "__main__":
    main()
