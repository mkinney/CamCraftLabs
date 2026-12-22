"""Compares camcraft-postcheck findings with the errors of LinuxCNC rs274 on the same programs.

CamCraftLabs#663. rs274 (GPL) is never imported or linked: this script only reads the text that
rs274 printed (in its own container, lane/nc-sim-rs274.sh) and the JSON that the postcheck
example printed. Standard library only; run with `python3 -I`.

usage: compare.py <programs-root> <list-file> <canon-dir> <postcheck-dir>

<list-file> has one program path (relative to <programs-root>) per line. Repeated literal
paths are compared once, in first-seen order. For each program it
reads <canon-dir>/<path>.canon (rs274 output) and <postcheck-dir>/<path>.json (one postcheck
report). An rs274 error is a message line followed by the text of the block it names; the block
is found in the program by its text. Agreement requires exactly one matching source line.
Missing or repeated block text leaves the rs274 error unlocated and does not hide any
postcheck finding. Prints agreement, differences and unlocated errors. Empty selections and
malformed checker findings, blank rs274 output or non-UTF-8 evidence exit 2 without
replacing compare.json; missing evidence exits 2. Report save failures also exit 2 without
success summaries; recovery: docs/tools/postcheck-report-save.md.
An output path that aliases an input is refused: docs/tools/postcheck-output-collisions.md.
Completed comparisons exit 0 even on differences, which remain non-blocking
(docs/decisions/663-post-checker.md).
Blank source programs exit 2; recovery: docs/tools/postcheck-blank-program.md.
Whitespace matching and recovery: docs/tools/postcheck-evidence-whitespace.md.
"""

import json
import math
import os
import re
import sys
import tempfile
from pathlib import Path

# Rust str::trim uses Unicode White_Space. Python also strips U+001C..U+001F,
# which the checker retains; those bytes must never disappear from evidence.
CHECKER_WHITESPACE = (
    "\t\n\v\f\r \u0085\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005"
    "\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000"
)
CANON = re.compile(r"^\d+[^\S\x1c-\x1f]+N\.\.\.\.\.[^\S\x1c-\x1f]")
MAX_JSON_DEPTH = 128
ASCII_UPPER = str.maketrans("abcdefghijklmnopqrstuvwxyz", "ABCDEFGHIJKLMNOPQRSTUVWXYZ")


def rs274_errors(text):
    """(message, block) pairs from rs274 output: non-canonical lines come in pairs."""
    out, pending = [], None
    for line in source_lines(text):
        s = line.strip(CHECKER_WHITESPACE)
        if CANON.match(s) or s in ("", "executing"):
            continue
        if pending is None:
            pending = s
        else:
            out.append((pending, s))
            pending = None
    if pending is not None:
        out.append((pending, ""))
    return out


def source_lines(program):
    """Rust str::lines boundaries: LF/CRLF, without a trailing empty line."""
    lines = program.split("\n")
    return lines[:-1] if lines[-1] == "" else lines


def unique_object(pairs):
    """Reject ambiguous JSON objects, including objects in extra metadata."""
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate object key")
        result[key] = value
    return result


def refuse_constant(value):
    raise ValueError("non-finite JSON number")


def validate_json_values(value, depth=0):
    """Require finite JSON numbers and Unicode scalar strings throughout."""
    if depth > MAX_JSON_DEPTH:
        raise ValueError(f"JSON nesting exceeds supported depth {MAX_JSON_DEPTH}")
    if isinstance(value, str):
        value.encode("utf-8")
    elif isinstance(value, float) and not math.isfinite(value):
        raise ValueError("non-finite JSON number")
    elif isinstance(value, dict):
        for key, item in value.items():
            validate_json_values(key, depth + 1)
            validate_json_values(item, depth + 1)
    elif isinstance(value, list):
        for item in value:
            validate_json_values(item, depth + 1)


def read_report(path, line_count):
    """Validate every consumed finding field before filtering by severity."""
    try:
        report = json.loads(path.read_text(encoding="utf-8"),
                            object_pairs_hook=unique_object, parse_constant=refuse_constant)
        try:
            validate_json_values(report)
        except UnicodeEncodeError as error:
            raise ValueError("invalid Unicode string") from error
        if not isinstance(report, dict) or not isinstance(report.get("findings"), list):
            raise ValueError("findings must be an array in a report object")
        for index, finding in enumerate(report["findings"], 1):
            reason = None
            if not isinstance(finding, dict):
                reason = "must be an object"
            elif finding.get("severity") not in ("error", "warning"):
                reason = "severity must be error or warning"
            elif type(finding.get("line")) is not int or not 1 <= finding["line"] <= line_count:
                reason = "line must be an integer within the program's 1-based lines"
            elif not isinstance(finding.get("check"), str) or not finding["check"].strip():
                reason = "check must be a nonempty string"
            elif not isinstance(finding.get("message"), str):
                reason = "message must be a string"
            if reason:
                raise ValueError(f"finding {index}: {reason}")
    except RecursionError as error:
        raise ValueError(f"invalid checker report {path}: JSON nesting exceeds supported depth "
                         f"{MAX_JSON_DEPTH}") from error
    except (OSError, ValueError) as error:
        raise ValueError(f"invalid checker report {path}: {error}") from error
    return report


def block_key(block):
    """Normalize ASCII letter case without merging distinct Unicode evidence."""
    return block.strip(CHECKER_WHITESPACE).translate(ASCII_UPPER)


def source_index(program):
    """Index normalized nonempty blocks, preserving every 1-based candidate line."""
    index = {}
    for number, line in enumerate(source_lines(program), 1):
        block = block_key(line)
        if block:
            index.setdefault(block, []).append(number)
    return index


def read_evidence(path, kind):
    """Decode losslessly so distinct source bytes cannot become matching blocks."""
    try:
        with path.open(encoding="utf-8", newline="") as source:
            return source.read()
    except UnicodeDecodeError as error:
        raise ValueError(f"invalid {kind} {path}: expected UTF-8") from error


def compare(root, rel, canon_dir, pc_dir):
    program = read_evidence(root / rel, "program")
    if not program.strip(CHECKER_WHITESPACE):
        raise ValueError(f"invalid program {root / rel}: no program text; "
                         "regenerate the source and rerun both checks")
    canon_path = canon_dir / (rel + ".canon")
    pc_path = pc_dir / (rel + ".json")
    report = read_report(pc_path, len(source_lines(program))) if pc_path.exists() else None
    if not canon_path.exists() or report is None:
        return {"program": rel, "missing": [str(p) for p in (canon_path, pc_path) if not p.exists()]}
    canon = read_evidence(canon_path, "rs274 output")
    if not canon.strip(CHECKER_WHITESPACE):
        raise ValueError(f"invalid rs274 output {canon_path}: empty evidence; rerun the interpreter")
    errs = rs274_errors(canon)
    pc = [f for f in report["findings"] if f["severity"] == "error"]
    pc_lines = {f["line"] for f in pc}
    index = source_index(program)
    both, rs_only, unlocated, matched = [], [], [], set()
    for message, block in errs:
        lines = index.get(block_key(block), [])
        if len(lines) != 1:
            unlocated.append({
                "lines": lines[:5],
                "candidate_count": len(lines),
                "reason": "ambiguous-block" if lines else "block-not-found",
                "rs274": message,
                "block": block,
            })
        elif lines[0] in pc_lines:
            both.append({"line": lines[0], "rs274": message, "block": block})
            matched.add(lines[0])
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
        "rs274_unlocated": unlocated,
        "postcheck_only": pc_only,
        "checked": report.get("checked"),
    }


def validate_destination(root, listing, rels, canon_dir, pc_dir):
    """Keep the summary from overwriting any selected input, including aliases."""
    destination = pc_dir / "compare.json"
    resolved = destination.resolve()
    inputs = [listing]
    for rel in rels:
        inputs.extend((root / rel, canon_dir / (rel + ".canon"), pc_dir / (rel + ".json")))
    for path in inputs:
        if (resolved == path.resolve()
                or (destination.exists() and path.exists() and destination.samefile(path))):
            raise ValueError(f"comparison output {destination} aliases input {path}; "
                             "rename the program or use separate evidence directories; "
                             "see docs/tools/postcheck-output-collisions.md")


def save_results(pc_dir, results):
    """Publish a complete report by replacement; retain old evidence on failure."""
    temporary = None
    destination = pc_dir / "compare.json"
    try:
        pc_dir.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(
            mode="w", encoding="utf-8", dir=pc_dir, prefix=".compare-", delete=False
        ) as report:
            temporary = Path(report.name)
            report.write(json.dumps({"results": results}) + "\n")
        os.replace(temporary, destination)
    except OSError as error:
        raise ValueError(
            f"cannot save comparison {destination}: {error}; "
            "check output space and permissions, then rerun"
        ) from error
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def main(argv):
    if len(argv) != 5:
        print("usage: compare.py <programs-root> <list-file> <canon-dir> <postcheck-dir>", file=sys.stderr)
        return 2
    root, lst, canon_dir, pc_dir = (Path(a) for a in argv[1:])
    # Match run.sh's IFS= read -r: spaces and tabs belong to the program name.
    try:
        with lst.open(encoding="utf-8", newline="") as listing:
            rels = list(dict.fromkeys(
                l for l in listing.read().split("\n") if l and not l.startswith("#")))
    except (OSError, UnicodeDecodeError) as error:
        reason = "expected UTF-8" if isinstance(error, UnicodeDecodeError) else str(error)
        print(f"postcheck: cannot read program list {lst}: {reason}", file=sys.stderr)
        return 2
    if not rels:
        print("postcheck: no programs selected; add a program path to the list", file=sys.stderr)
        return 2
    try:
        validate_destination(root, lst, rels, canon_dir, pc_dir)
        results = [compare(root, r, canon_dir, pc_dir) for r in rels]
        save_results(pc_dir, results)
    except (OSError, ValueError) as error:
        print(f"postcheck: {error}", file=sys.stderr)
        return 2
    for r in results:
        if "missing" in r:
            print(f"== {r['program']}: missing {', '.join(r['missing'])}")
            continue
        print(
            f"== {r['program']}: rs274 {r['rs274_errors']} errors, postcheck {r['postcheck_errors']}; "
            f"both {len(r['both'])}, rs274 only {len(r['rs274_only'])}, "
            f"rs274 unlocated {len(r['rs274_unlocated'])}, postcheck only {len(r['postcheck_only'])}"
        )
        for e in r["rs274_only"][:10]:
            print(f"  rs274 only, lines {e['lines']}: {e['rs274']} | {e['block']}")
        for e in r["rs274_unlocated"][:10]:
            print(
                f"  rs274 unlocated ({e['reason']}, {e['candidate_count']} candidates), "
                f"lines {e['lines']}: {e['rs274']} | {e['block']}"
            )
        for e in r["postcheck_only"][:10]:
            print(f"  postcheck only, line {e['line']}: {e['check']}: {e['message']}")
    return 2 if any("missing" in result for result in results) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
