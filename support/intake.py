"""Turn an accepted support-report issue form into a row of data/support/support.toml.

Provenance: our own tool for CamCraftLabs#39 and #40; the row fields are NeoTech/Camcraft#5162.
A person accepts a report: this script only prepares the row, and a pull request
that a person reviews adds it. It prints the row by default and writes only with
--write. It validates the whole file with the rules of supportlib before it writes.

    gh issue view <N> --json body -q .body | python3 -I support/intake.py --issue <N> [--write]

The form cannot ask for Native or Pending. A report for an older post file
(its hash is not the current one) is added only with --older-post: a person decides.
No e-mail address is stored: the tester and the notes are checked for one.

A machine, control or material typed by hand does not fail the report. The script prints the nearest
known names (a spelling variant), and with --write also records the machine as a candidate in
data/support/candidates.toml (vendor, model, control, the issue number; no name of a person).

With --write the post's row in data/support/status.toml follows the report (support/status_row.py).
"""

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import formlib as fl
import status_row
import statuslib as st
import supportlib as sl
from formlib import IntakeError  # noqa: F401  (re-exported: tests and callers use intake.IntakeError)

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"

ORDER = ["Post", *fl.MACHINE_LABELS, "Feature", "Tier", "Evidence", "Material", "Material not on the list",
         "CamCraft release", "Post file hash (SHA-256)", "Tester", "Notes", "Before you send"]
# The form labels and the row fields they fill directly.
LABELS = {"Post": "post", "Feature": "feature", "Tier": "tier", "Evidence": "evidence",
          "CamCraft release": "release", "Post file hash (SHA-256)": "post_hash", "Tester": "tester",
          "Notes": "notes", "NC software version": "nc_software"}


class Lists:
    """The data that the pick lists come from."""

    def __init__(self, d):
        d = Path(d)
        _c, self.posts = sl.load_posts(d / "posts.toml")
        _m, self.machines = st.load_machines(d / "machines.toml")
        self.types, self.caps = st.load_capabilities(d / "capabilities.toml")
        self.cap_names = {c["name"] for c in self.caps}
        self.families = st.load_materials(d / "materials.toml")
        self.materials = st.material_options(self.families)
        self.controls = st.controls(self.posts, d.parent / "ncfacts")
        self.candidates = st.load_candidates(d / "candidates.toml") if (d / "candidates.toml").exists() else []


def parse_form(body):
    return fl.parse_form(body, ORDER)


def to_row(s, issue, older_post, lists):
    """Return (row, machine, control entry); raise IntakeError when a field is not what the form allows."""
    fl.need(s, ORDER[:-1])
    row = {}
    for lab, field in LABELS.items():
        value = s[lab]
        row[field] = value.strip() if field == "notes" else " ".join(value.split())
    machine = fl.resolve_machine(s, lists.machines, lists.types, lists.cap_names)
    control, control_unknown, control_sugg = fl.resolve_control(s, lists.controls)
    row.update(machine=machine["machine"], control=control, machine_type=machine["type"],
               capabilities=machine["capabilities"], materials=[fl.resolve_material(s, lists.materials)])
    row["post_hash"] = row["post_hash"].lower()
    if row["tier"] in ("Native", "Pending"):
        raise IntakeError(f"the form cannot ask for {row['tier']}; a maintainer sets it in the pull request")
    if issue is not None:
        row["notes"] = (row["notes"] + "\n" if row["notes"] else "") + f"report: CamCraftLabs#{issue}"
    if older_post:
        row["older_post"] = True
    return row, machine, (control, control_unknown, control_sugg)


def toml_block(row):
    lines = ["[[report]]"]
    for k in sl.FIELDS:
        lines.append(f"{k} = {json.dumps(row[k], ensure_ascii=False)}")
    for k in ("machine_type", "capabilities", "materials"):
        if k in row:
            lines.append(f"{k} = {json.dumps(row[k], ensure_ascii=False)}")
    if row.get("older_post"):
        lines.append("older_post = true")
    return "\n".join(lines) + "\n"


def candidate_text(lists, machine, control, issue):
    """The new candidates.toml text for a machine that is not on the list, or None.

    A machine that is on the list is never a candidate, whatever control was typed
    (check_candidates rejects it). The text is checked with the candidate rules before it is returned.
    """
    if not machine["unknown"] or issue is None:
        return None
    entry = dict(vendor=machine["vendor"], model=machine["model"], control=control, type=machine["type"],
                 capabilities=machine["capabilities"])
    text = st.candidate_toml(st.register_candidate(lists.candidates, entry, f"CamCraftLabs#{issue}"))
    problems = st.check_candidates(tomllib.loads(text).get("candidate", []), lists.machines, lists.types, lists.caps)
    if problems:
        raise IntakeError("\n".join(str(p) for p in problems))
    return text


def accept(body, issue, older_post, support_path, d=DATA):
    """Return (support text, candidates text or None, row, notes), or raise IntakeError with every problem.

    `notes` are lines for the person: spelling suggestions and differences from the machine file.
    """
    lists = Lists(d)
    row, machine, (control, control_unknown, control_sugg) = to_row(parse_form(body), issue, older_post, lists)
    current = sl.read_text(support_path)
    if issue is not None and re.search(rf"report: CamCraftLabs#{issue}\b", current):
        raise IntakeError(f"issue {issue} is already in support.toml (report: CamCraftLabs#{issue})")
    new = current.rstrip("\n") + "\n\n" + toml_block(row)
    reports = tomllib.loads(new).get("report", [])
    problems = sl.check_rows(reports, lists.posts) + st.check_report_picks(reports, lists.types, lists.caps, lists.families)
    if problems:
        raise IntakeError("\n".join(str(p) for p in problems))
    notes = []
    if machine["suggestions"]:
        notes.append(f"machine typed by hand; nearest known names: {machine['suggestions']}")
    if control_sugg:
        notes.append(f"control typed by hand; nearest known names: {control_sugg}")
    if machine["differences"]:
        notes.append(f"capabilities differ from the machine file (a candidate change, not applied): {machine['differences']}")
    cands = candidate_text(lists, machine, control, issue)
    if cands is not None:
        notes.append("recorded as a candidate machine in candidates.toml")
    elif control_unknown and not machine["unknown"]:
        notes.append("control typed by hand on a machine that is on the list: not recorded as a candidate")
    return new, cands, row, notes


def status_text(support_text, post, d=DATA, today=None):
    """The new status.toml text that goes with a new support.toml text, or None when nothing moves.

    The first report of a post moves its stage: the two files change in one pull request
    (CamCraftLabs#98), because the status rules refuse one without the other.
    """
    d = Path(d)
    return status_row.refresh(sl.read_text(d / "status.toml"), post, tomllib.loads(support_text).get("report", []),
                              sl.load_checks(d / "software-checks.toml"), today)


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
        new, cands, row, notes = accept(body, args.issue, args.older_post, d / "support.toml", d)
        status = status_text(new, row["post"], d)
    except IntakeError as e:
        print(f"not accepted:\n{e}", file=sys.stderr)
        raise SystemExit(1)
    for n in notes:
        print(f"note: {n}", file=sys.stderr)
    if args.write:
        (d / "support.toml").write_text(new, encoding="utf-8")
        if cands is not None:
            (d / "candidates.toml").write_text(cands, encoding="utf-8")
        if status is not None:
            (d / "status.toml").write_text(status, encoding="utf-8")
            print(f"updated the status row of {row['post']} in {d / 'status.toml'}", file=sys.stderr)
        print(f"added a row for {row['post']} / {row['feature']} to {d / 'support.toml'}", file=sys.stderr)
    else:
        print(toml_block(row))


if __name__ == "__main__":
    main()
