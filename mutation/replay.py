"""Replay of the mutation check on merged CamCraft PRs (CamCraftLabs#55).

    python3 -I mutation/replay.py --scratch-clone DIR --out OUT [--list mutation/replay-prs.txt]
        [--only PR ...] [--list-only]

The list has one "PR MERGE_SHA" per line. One PR at a time, at low priority
(`nice`, CARGO_BUILD_JOBS=4 unless set). The results of each PR go to OUT/<PR>/;
OUT/replay.md is the table of all PRs. Original design; no outside source."""

import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent


def read_list(path: Path) -> list:
    """`PR SHA` lines -> [(pr, sha)]; blank lines and `#` comments are skipped."""
    out = []
    for raw in path.read_text().splitlines():
        line = raw.split("#", 1)[0].strip()
        if line:
            pr, sha = line.split()[:2]
            out.append((pr, sha))
    return out


def table(rows: list) -> str:
    """[(pr, wall seconds, results)] -> one Markdown row per crate."""
    lines = [
        "| PR | Crate | Safety | Mutants | Caught | Missed | Timeout | Unviable | Wall (s) | Note |",
        "|---|---|---|---|---|---|---|---|---|---|",
    ]
    for pr, wall, results in rows:
        if not results:
            lines.append(f"| #{pr} | (none) | | 0 | | | | | {wall} | no product source changed |")
        for r in results:
            lines.append(
                f"| #{pr} | {r['crate']} | {'yes' if r['safety'] else 'no'} | {r['total']} | "
                f"{r['caught']} | {len(r['missed'])} | {r['timeout']} | {r['unviable']} | {wall} | "
                f"{r.get('note') or ''} |"
            )
    return "\n".join(lines) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--scratch-clone", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--list", default=str(HERE / "replay-prs.txt"))
    ap.add_argument("--only", nargs="*", help="replay only these PR numbers")
    ap.add_argument("--list-only", action="store_true")
    a = ap.parse_args(argv)
    out = Path(a.out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    env.setdefault("CARGO_BUILD_JOBS", "4")
    env.setdefault("CARGO_TARGET_DIR", str(out / "target"))
    rows = []
    for pr, sha in read_list(Path(a.list)):
        if a.only and pr not in a.only:
            continue
        cmd = [sys.executable, "-I", str(HERE / "mutation_check.py"), "--scratch-clone", a.scratch_clone,
               "--head", sha, "--out", str(out / pr)]
        if a.list_only:
            cmd.append("--list-only")
        start = time.monotonic()
        with open(out / f"{pr}.console.txt", "w") as log:
            code = subprocess.run(cmd, stdout=log, stderr=subprocess.STDOUT, env=env).returncode
        wall = round(time.monotonic() - start)
        res_file = out / pr / "results.json"
        results = json.loads(res_file.read_text()) if res_file.exists() else []
        rows.append((pr, wall, results))
        with open(out / "log.txt", "a") as log:
            log.write(f"{pr} rc={code} wall={wall}s\n")
        (out / "replay.md").write_text(table(rows))
    print((out / "replay.md").read_text())
    return 0


if __name__ == "__main__":
    sys.exit(main())
