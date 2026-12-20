"""The report of Make Parametric's corpus run (CamCraftLabs#742): corpus.json with every row, and
corpus.md, the table that the CI run shows in its summary. Original code.
`follows` counts of the parameters tried; `returns` of those that SolidCraft changed (not refused).
"""
import json
import os

HEAD = ["design", "inputs", "groups (ticked)", "applied", "rebuild ok", "follows", "returns", "result"]
RESULTS = ["pass", "fail", "incomplete", "nothing", "not opened"]


def totals(rows):
    """How many designs have each result, and the sums over the designs."""
    out = {r: sum(1 for x in rows if x["result"] == r) for r in RESULTS}
    out["designs"] = len(rows)
    for key in ("inputs", "groups", "applied", "refused", "returns", "not_run"):
        out[key] = sum(x.get(key) or 0 for x in rows)
    for key in ("ok", "no effect", "limit", "moves", "fail"):
        out[f"changed: {key}"] = sum(x.get("changed", {}).get(key, 0) for x in rows)
    out["tried"] = sum(sum(x.get("changed", {}).values()) for x in rows)
    return out


def short(design):
    return os.path.splitext(os.path.basename(design))[0]


def labels(rows):
    """Each design's short name, with its folder when two designs share one."""
    names = [short(r["design"]) for r in rows]
    return [n if names.count(n) == 1 else f"{os.path.basename(os.path.dirname(r['design']))}/{n}"
            for n, r in zip(names, rows)]


def cell(text):
    """`text` in a table cell: one line, no column breaks."""
    return " ".join(str(text).split()).replace("|", "\\|")


def line(label, r):
    if "groups" not in r:
        return [label, "", "", "", "", "", "", r["result"]]
    if not r["groups"]:
        return [label, 0, 0, "", "", "", "", r["result"]]
    changed = r.get("changed", {})
    tried = sum(changed.values())
    follows = changed.get("ok", 0) + changed.get("no effect", 0)
    rebuilt = not any(f["step"].startswith("apply") for f in r["failures"] + r.get("limits", []))
    return [label, r["inputs"], f"{r['groups']} ({r['ticked']})", r.get("applied", 0),
            "yes" if rebuilt else "no",
            f"{follows}/{tried}", f"{r.get('returns', 0)}/{tried - r.get('refused', 0)}",
            r["result"]]


def table(head, lines):
    rows = [head, ["---"] * len(head), *lines]
    return "\n".join("| " + " | ".join(cell(c) for c in r) + " |" for r in rows)


def notes(rows, names, key):
    """The rows of one kind of note: design, parameter, the features that use it, why."""
    out = []
    for name, r in zip(names, rows):
        for x in r.get(key) or []:
            inputs = ", ".join(x["inputs"][:3]) + (", ..." if len(x["inputs"]) > 3 else "")
            out.append([name, x["parameter"] or x["step"], inputs, x["why"][:300]])
    return out


def markdown(report):
    rows, t = report["designs"], report["totals"]
    names = labels(rows)
    part = t["designs"] < report.get("expected_count", 0)
    out = [(f"**Not finished: {t['designs']} of {report['expected_count']} designs.** " if part else "")
           + f"{t['designs']} designs of {report['repository']} at `{report['commit'][:8]}`, "
           f"{report['solidcraft_cli']}: " + ", ".join(f"{t[r]} {r}" for r in RESULTS) + ".", "",
           table(HEAD, [line(n, r) for n, r in zip(names, rows)])]
    for key, title in (("failures", "Failures"),
                       ("limits", "Changes that do the same when the number is typed by hand"),
                       ("moves", "Right size, other place than when the number is typed by hand")):
        found = notes(rows, names, key)
        if found:
            out += ["", f"### {title}", "",
                    table(["design", "parameter", "inputs", "reason"], found)]
    closed = [[n, r["not_opened"][:300]] for n, r in zip(names, rows) if r.get("not_opened")]
    if closed:
        out += ["", "### Not opened", "", table(["design", "reason"], closed)]
    before = [[n, f, e[:300]] for n, r in zip(names, rows)
              for f, e in (r.get("failing_before") or {}).items()]
    if before:
        out += ["", "### Features that fail before the plugin runs", "",
                table(["design", "feature", "reason"], before)]
    return "\n".join(out) + "\n"


def write(report, folder):
    with open(os.path.join(folder, "corpus.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=1)
        f.write("\n")
    with open(os.path.join(folder, "corpus.md"), "w", encoding="utf-8") as f:
        f.write(markdown(report))
