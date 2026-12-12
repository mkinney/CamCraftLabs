"""Send a four-number report through the /report path and turn it into its support row.

Provenance: our own tool for CamCraftLabs#170 (the last step of CamCraftLabs#105). It chains the
code the report path already runs, unchanged: support/reportlib.py grades the four numbers and
writes the form body that the /report link fills (the Discord bot and the evaluation page carry
the same, kept equal by a drift test), and support/intake.py turns that body into the row with
every rule checked. Python 3.11+, standard library only.

It is for a report that a person sends with the four numbers but without opening a report issue
(the issue is CamCraftLabs#170 for the first real report). The row is then added in a pull request
that a second person reviews, as for any report. It prints the row by default and writes only with
--write. The two fields a person fills on GitHub are arguments here: --nc-software and --agree
(the form's tick box). Without them nothing is made.

    python3 -I support/report_row.py --post "Tormach PathPilot" --machine "Tormach 770MX" \\
        --issue 170 --nc-software "PathPilot v2.14.4" --tester <handle> --agree \\
        1.251 0.757 0.371 0.099 [--notes TEXT] [--units inch|mm] [--write]
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intake
import reportlib
from formlib import IntakeError

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"


def body_for(loaded, post, machine, numbers, tester, nc_software, notes="", units=None, agree=False):
    """The report form body the /report link fills, with the two fields a person adds.

    Returns (body, graded). Raises ReportError for a post, machine or number the path refuses,
    and IntakeError when a person's field is missing.
    """
    if not agree:
        raise IntakeError(f"the tick box is not ticked: '{reportlib.AGREE}' (pass --agree)")
    if not " ".join(nc_software.split()):
        raise IntakeError("the NC software version is empty (pass --nc-software)")
    if not " ".join(tester.split()):
        raise IntakeError("the tester is empty: a handle is enough (pass --tester)")
    if len(numbers) != len(reportlib.ORDER):
        raise IntakeError(f"give four numbers: {', '.join(reportlib.ORDER)}")
    m = reportlib.find_machine(loaded, machine)
    name, _post = reportlib.find_post(loaded, post)
    graded = reportlib.grade_all(loaded, numbers, units)
    text = reportlib.notes_text(loaded, name, m["model"], graded, notes)
    body = reportlib.form_body(loaded, name, m, tester, graded, text, nc_software=nc_software, checked=True)
    return body, graded


def make(post, machine, numbers, issue, tester, nc_software, notes="", units=None, agree=False, d=DATA,
         support_path=None):
    """Return (support text, row, graded, notes for the person) or raise IntakeError / ReportError.

    The lists come from the data folder `d`; the rows from `support_path` (default: its support.toml).
    """
    d = Path(d)
    support_path = Path(support_path) if support_path else d / "support.toml"
    body, graded = body_for(reportlib.load(d), post, machine, numbers, tester, nc_software, notes, units, agree)
    new, cands, row, said = intake.accept(body, issue, False, support_path, d)
    if cands is not None:
        raise IntakeError("the machine is not on the list: file the full form instead")
    return new, row, graded, said


def main(argv=None, d=DATA, support_path=None):
    ap = argparse.ArgumentParser(description="the /report path: four numbers in, the support row out")
    ap.add_argument("--post", required=True)
    ap.add_argument("--machine", required=True)
    ap.add_argument("--issue", type=int, required=True, help="the issue that records the report")
    ap.add_argument("--tester", required=True, help="a handle; no e-mail address")
    ap.add_argument("--nc-software", required=True, help="the NC software and its version")
    ap.add_argument("--agree", action="store_true", help=f"tick the box: {reportlib.AGREE}")
    ap.add_argument("--notes", default="")
    ap.add_argument("--units", choices=["inch", "mm"])
    ap.add_argument("--write", action="store_true", help="write data/support/support.toml (default: print the row)")
    ap.add_argument("numbers", type=float, nargs=4, metavar="N", help="length X, width Y, bore diameter, bore depth")
    a = ap.parse_args(argv)
    try:
        new, row, graded, said = make(a.post, a.machine, a.numbers, a.issue, a.tester, a.nc_software,
                                      a.notes, a.units, a.agree, d, support_path)
        status = intake.status_text(new, row["post"], d)
    except (IntakeError, reportlib.ReportError) as e:
        print(f"not accepted:\n{e}", file=sys.stderr)
        return 1
    out = ", ".join(r["label"] for r in graded["out"]) or "none"
    print(f"the bands propose {graded['tier']} ({graded['units']}; out of band: {out})", file=sys.stderr)
    for n in said:
        print(f"note: {n}", file=sys.stderr)
    if a.write:
        target = Path(support_path) if support_path else Path(d) / "support.toml"
        target.write_text(new, encoding="utf-8")
        if status is not None:  # beside the support file that was written
            beside = target.with_name("status.toml")
            beside.write_text(status, encoding="utf-8")
            print(f"updated the status row of {row['post']} in {beside}", file=sys.stderr)
        print(f"added a row for {row['post']} / {row['feature']} to {target}", file=sys.stderr)
    else:
        print(intake.toml_block(row), end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
