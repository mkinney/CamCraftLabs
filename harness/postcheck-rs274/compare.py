"""Compares camcraft-postcheck findings with the errors of LinuxCNC rs274 on the same programs.

CamCraftLabs#663. rs274 (GPL) is never imported or linked: this script only reads the text that
rs274 printed (in its own container, lane/nc-sim-rs274.sh) and the JSON that the postcheck
example printed. Standard library only; run with `python3 -I`.

usage: compare.py <programs-root> <list-file> <canon-dir> <postcheck-dir>

<list-file> has one program path (relative to <programs-root>) per line. For each program it
reads <canon-dir>/<path>.canon (rs274 output) and <postcheck-dir>/<path>.json (one postcheck
report). An rs274 error is a message line followed by the text of the block it names; the block
is found in the program by its text. Prints, per program, the errors both found on the same
line, those only rs274 found and those only postcheck found. Exit 0 always: the lane is
non-blocking until its results have been reviewed (docs/decisions/663-post-checker.md).
"""

import json
import re
import sys
from pathlib import Path

CANON = re.compile(r"^\s*\d+\s+N\.\.\.\.\.\s")


def rs274_errors(text):
    """(message, block) pairs from rs274 output: non-canonical lines come in pairs."""
    out, pending = [], None
    for line in text.splitlines():
        s = line.strip()
        if CANON.match(line) or s in ("", "executing"):
            continue
        if pending is None:
            pending = s
        else:
            out.append((pending, s))
            pending = None
    if pending is not None:
        out.append((pending, ""))
    return out


def lines_of(program, block):
    """1-based lines of the program whose text (trimmed, upper case) is the block."""
    want = block.strip().upper()
    return [i + 1 for i, l in enumerate(program.splitlines()) if want and l.strip().upper() == want]


def compare(root, rel, canon_dir, pc_dir):
    program = (root / rel).read_text(errors="replace")
    canon_path = canon_dir / (rel + ".canon")
    pc_path = pc_dir / (rel + ".json")
    if not canon_path.exists() or not pc_path.exists():
        return {"program": rel, "missing": [str(p) for p in (canon_path, pc_path) if not p.exists()]}
    errs = rs274_errors(canon_path.read_text(errors="replace"))
    report = json.loads(pc_path.read_text())
    pc = [f for f in report["findings"] if f["severity"] == "error"]
    pc_lines = {f["line"] for f in pc}
    both, rs_only, matched = [], [], set()
    for message, block in errs:
        lines = lines_of(program, block)
        hit = [n for n in lines if n in pc_lines]
        if hit:
            both.append({"line": hit[0], "rs274": message, "block": block})
            matched.update(hit)
        else:
            rs_only.append({"lines": lines[:5], "rs274": message, "block": block})
    pc_only = [
        {"line": f["line"], "check": f["check"], "message": f["message"]}
        for f in pc
        if f["line"] not in matched
    ]
    return {
        "program": rel,
        "rs274_errors": len(errs),
        "postcheck_errors": len(pc),
        "both": both,
        "rs274_only": rs_only,
        "postcheck_only": pc_only,
        "checked": report.get("checked"),
    }


def main(argv):
    if len(argv) != 5:
        print("usage: compare.py <programs-root> <list-file> <canon-dir> <postcheck-dir>", file=sys.stderr)
        return 2
    root, lst, canon_dir, pc_dir = (Path(a) for a in argv[1:])
    rels = [l.strip() for l in lst.read_text().splitlines() if l.strip() and not l.startswith("#")]
    results = [compare(root, r, canon_dir, pc_dir) for r in rels]
    for r in results:
        if "missing" in r:
            print(f"== {r['program']}: missing {', '.join(r['missing'])}")
            continue
        print(
            f"== {r['program']}: rs274 {r['rs274_errors']} errors, postcheck {r['postcheck_errors']}; "
            f"both {len(r['both'])}, rs274 only {len(r['rs274_only'])}, postcheck only {len(r['postcheck_only'])}"
        )
        for e in r["rs274_only"][:10]:
            print(f"  rs274 only, lines {e['lines']}: {e['rs274']} | {e['block']}")
        for e in r["postcheck_only"][:10]:
            print(f"  postcheck only, line {e['line']}: {e['check']}: {e['message']}")
    pc_dir.mkdir(parents=True, exist_ok=True)
    (pc_dir / "compare.json").write_text(json.dumps({"results": results}) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
