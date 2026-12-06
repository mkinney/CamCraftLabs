"""Turn an accepted support-report issue form into a row of data/support/support.toml.

Provenance: our own tool for CamCraftLabs#39; the row fields are NeoTech/Camcraft#5162.
A person accepts a report: this script only prepares the row, and a pull request
that a person reviews adds it. It prints the row by default and writes only with
--write. It validates the whole file with the rules of supportlib before it writes.

    gh issue view <N> --json body -q .body | python3 -I support/intake.py --issue <N> [--write]

The form cannot ask for Native or Pending. A report for an older post file
(its hash is not the current one) is added only with --older-post: a person decides.
No e-mail address is stored: the tester and the notes are checked for one.
"""

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import supportlib as sl

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"

# The form labels (.github/ISSUE_TEMPLATE/support-report.yml) and the row fields.
LABELS = {
    "Post": "post", "Machine": "machine", "Control model": "control", "NC software": "nc_software",
    "Feature": "feature", "Tier": "tier", "Evidence": "evidence", "CamCraft release": "release",
    "Post file hash (SHA-256)": "post_hash", "Tester": "tester", "Notes": "notes",
}


class IntakeError(Exception):
    pass


def parse_form(body):
    """Read the form's `### Label` sections, splitting only at the form's own labels.

    The labels are taken in form order; Notes runs up to `### Before you send` (or the
    end), so a `### ` line inside the Notes text stays Notes text. A label that appears
    twice, or out of order, is refused: the body is not an untouched form.
    """
    text = body.replace("\r\n", "\n")
    order = list(LABELS) + ["Before you send"]
    heads = [(m.start(), m.end(), m.group(1).strip())
             for m in re.finditer(r"^### +(.+?)\s*$", text, flags=re.M)]
    sections, nxt = {}, 0  # nxt: index in `order` of the next label we accept
    marks = []
    for start, end, label in heads:
        if label not in order:
            continue  # free text inside a field (only Notes can hold it)
        idx = order.index(label)
        if any(l == label for _, _, l in marks):
            raise IntakeError(f"the section '{label}' appears twice: the body was edited, a person must look")
        if idx < nxt:
            raise IntakeError(f"the section '{label}' is out of order: the body was edited, a person must look")
        # text between two known labels belongs to the first; only Notes may hold a '### ' line
        marks.append((start, end, label))
        nxt = idx + 1
    for i, (start, end, label) in enumerate(marks):
        stop = marks[i + 1][0] if i + 1 < len(marks) else len(text)
        value = text[end:stop].strip()
        if label != "Notes" and re.search(r"^### ", value, flags=re.M):
            raise IntakeError(f"the section '{label}' holds a '### ' line: the body was edited, a person must look")
        sections[label] = "" if value == "_No response_" else value
    return sections


def to_row(sections, issue, older_post):
    missing = [lab for lab in LABELS if lab not in sections]
    if missing:
        raise IntakeError(f"the form has no section {missing}: is this a support report?")
    row = {}
    for lab, field in LABELS.items():
        value = sections[lab]
        row[field] = value.strip() if field == "notes" else " ".join(value.split())
    row["post_hash"] = row["post_hash"].lower()
    if row["tier"] in ("Native", "Pending"):
        raise IntakeError(f"the form cannot ask for {row['tier']}; a maintainer sets it in the pull request")
    if issue is not None:
        row["notes"] = (row["notes"] + "\n" if row["notes"] else "") + f"report: CamCraftLabs#{issue}"
    if older_post:
        row["older_post"] = True
    return row


def toml_block(row):
    lines = ["[[report]]"]
    for k in sl.FIELDS:
        lines.append(f"{k} = {json.dumps(row[k], ensure_ascii=False)}")
    if row.get("older_post"):
        lines.append("older_post = true")
    return "\n".join(lines) + "\n"


def accept(body, issue, older_post, support_path, posts_path):
    """Return (new text of support.toml, row), or raise IntakeError with every problem."""
    _commit, posts = sl.load_posts(posts_path)
    row = to_row(parse_form(body), issue, older_post)
    current = sl.read_text(support_path)
    if issue is not None and re.search(rf"report: CamCraftLabs#{issue}\b", current):
        raise IntakeError(f"issue {issue} is already in support.toml (report: CamCraftLabs#{issue})")
    new = current.rstrip("\n") + "\n\n" + toml_block(row)
    problems = sl.check_rows(tomllib.loads(new).get("report", []), posts)
    if problems:
        raise IntakeError("\n".join(str(p) for p in problems))
    return new, row


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--issue", type=int, help="the issue number, kept in the notes")
    ap.add_argument("--older-post", action="store_true", help="mark the row: its hash is an older post file")
    ap.add_argument("--write", action="store_true", help="write data/support/support.toml (default: print the row)")
    ap.add_argument("--data", default=str(DATA))
    ap.add_argument("--body", help="read the issue body from this file instead of stdin")
    args = ap.parse_args()
    body = Path(args.body).read_text(encoding="utf-8") if args.body else sys.stdin.read()
    d = Path(args.data)
    try:
        new, row = accept(body, args.issue, args.older_post, d / "support.toml", d / "posts.toml")
    except IntakeError as e:
        print(f"not accepted:\n{e}", file=sys.stderr)
        raise SystemExit(1)
    if args.write:
        (d / "support.toml").write_text(new, encoding="utf-8")
        print(f"added a row for {row['post']} / {row['feature']} to {d / 'support.toml'}", file=sys.stderr)
    else:
        print(toml_block(row))


if __name__ == "__main__":
    main()
