"""The LABS-TP1 four-number report (CamCraftLabs#105): the grade the tolerance bands
give, and the support-report form body and pre-filled issue link a report is made of.

Provenance: our own tool for CamCraftLabs#105; the row fields and the form labels are
NeoTech/Camcraft#5162 and support/gen_form.py. The Discord bot carries the same grade
and the same link in Rust (crates/discord-bot/src/cmd_report.rs); the drift test in the
bot runs this module and demands the same answer, so the two cannot drift apart.
Python 3.11+, standard library only.

/report takes post, machine, the four numbers and optional notes; the grade comes only
from data/support/testpart.toml (no extra judgment); the link fills the form fields a
report can know (post file hash, CamCraft release, evidence, the proposed tier) and
leaves the two a person must do: the NC software version and the tick box. A person
still accepts each report: the row goes through support/intake.py in a pull request.
"""

import re
import tomllib
from pathlib import Path

# The four measurements, in the order the report and the sheet state them.
ORDER = ["length_x", "width_y", "bore_diameter", "bore_depth"]
EVIDENCE = "measured-part"
# The form's own consent label (support/gen_form.py); a report is never sent with it ticked.
AGREE = "I know a tier is not a safety certificate, and I put no private data in this report."
# The sections of the report form, in the order intake.py reads them (support/intake.py).
SECTIONS = ["Post", "Machine vendor", "Machine model", "Vendor and model not on the lists",
            "Machine type", "Machine type not on the list", "Capabilities", "Other capabilities",
            "Control", "Control not on the list", "NC software version", "Feature", "Tier",
            "Evidence", "Material", "Material not on the list", "CamCraft release",
            "Post file hash (SHA-256)", "Tester", "Notes", "Before you send"]


class ReportError(Exception):
    pass


def _num(v):
    """A measured value or a deviation: up to 4 decimals, no trailing zeros."""
    s = f"{v:.4f}".rstrip("0").rstrip(".")
    return s if s else "0"


def _fixed3(v):
    """A nominal or a band: three decimals, the way the sheet states them."""
    return f"{v:.3f}"


def load(data_dir):
    """The test-part report data: the four measurements, the tier proposal, the lists."""
    d = Path(data_dir)
    with open(d / "testpart.toml", "rb") as f:
        tp = tomllib.load(f)
    with open(d / "posts.toml", "rb") as f:
        posts_data = tomllib.load(f)
    with open(d / "machines.toml", "rb") as f:
        machines_data = tomllib.load(f)
    measures = {m["id"]: m for m in tp["measurement"]}
    if set(measures) != set(ORDER):
        raise ReportError(f"testpart.toml measures {sorted(measures)}, expected {ORDER}")
    return dict(tp=tp, measures=[measures[k] for k in ORDER], commit=posts_data["camcraft_commit"],
                posts={p["name"]: p for p in posts_data["post"]}, machines=list(machines_data["machine"]),
                posts_date=posts_data.get("camcraft_date", ""),
                machines_commit=machines_data["camcraft_commit"],
                machines_date=machines_data.get("camcraft_date", ""))


def find_machine(loaded, text):
    """A machine on the list by its model name (the autocomplete), or a ReportError.

    Accepted spellings: the model name, `vendor model`, or the form's `vendor | model`.
    """
    want = " ".join(text.split()).lower()
    for m in loaded["machines"]:
        if (m["model"].lower() == want or f"{m['vendor']} {m['model']}".lower() == want
                or f"{m['vendor']} | {m['model']}".lower() == want):
            return m
    near = sorted(m["model"] for m in loaded["machines"] if want and want.split()[0] in m["model"].lower())[:3]
    raise ReportError(f"`{text}` is not a machine on the list." + (f" Nearest: {', '.join(near)}." if near else "")
                      + " For a machine not on the list, file the full form instead.")


def find_post(loaded, text):
    """A shipped post by name (the autocomplete), or a ReportError."""
    for name, p in loaded["posts"].items():
        if name.lower() == " ".join(text.split()).lower():
            return name, p
    raise ReportError(f"`{text}` is not a shipped post. Pick one from the list that appears while you type.")


def infer_units(measures, values):
    """The unit the four numbers are in: the one whose nominal each number is nearest.

    A number nearer the other unit's nominal makes the four disagree, which is refused:
    the reporter sets the unit instead. Returns "inch" or "mm".
    """
    units = set()
    for m, v in zip(measures, values):
        d_inch = abs(v - m["nominal_inch"])
        d_mm = abs(v - m["nominal_mm"])
        units.add("inch" if d_inch <= d_mm else "mm")
    if len(units) != 1:
        raise ReportError("the four numbers do not agree on a unit; run the command again with units set "
                          "to inch or mm")
    return units.pop()


def grade_all(loaded, values, units=None):
    """grade() over the loaded measurements; `units` inferred when not given."""
    measures = loaded["measures"]
    if units not in ("inch", "mm"):
        units = infer_units(measures, values)
    tp = loaded["tp"]
    results, out = [], []
    for m, v in zip(measures, values):
        nominal = m["nominal_inch"] if units == "inch" else m["nominal_mm"]
        band = m["band_inch"] if units == "inch" else m["band_mm"]
        dev = v - nominal
        in_band = abs(dev) <= band + 1e-9
        r = dict(id=m["id"], label=m["label"], value=v, nominal=nominal, band=band,
                 deviation=dev, in_band=in_band)
        results.append(r)
        if not in_band:
            out.append(r)
    tier = tp["tier"]["any_out_of_band"] if out else tp["tier"]["all_in_band"]
    return dict(units=units, results=results, out=out, tier=tier)


def notes_text(loaded, post, machine, graded, user_notes=""):
    """The Notes field of the report: the part, the four numbers, the bands, the proposal."""
    lines = [f"{loaded['tp']['part']} support test part, {graded['units']} program, post {post} on {machine}.",
             "Measured with calipers:"]
    for r in graded["results"]:
        state = "in band" if r["in_band"] else f"OUT of band by {_num(abs(r['deviation']))}"
        lines.append(f"- {r['label']} {_num(r['value'])} (nominal {_fixed3(r['nominal'])}, "
                     f"band +/-{_fixed3(r['band'])}): {state}")
    lines.append(f"The bands propose {graded['tier']}: {loaded['tp']['tier']['rule']}")
    if user_notes.strip():
        lines.append(f"Reporter's notes: {' '.join(user_notes.split())}")
    return "\n".join(lines)


def link_params(loaded, post_name, post, machine, tester, graded, notes):
    """The query parameters of the pre-filled issue link, in form order."""
    release = loaded["commit"][:12]
    params = [
        ("post", post_name),
        ("vendor", machine["vendor"]),
        ("model", f"{machine['vendor']} | {machine['model']}"),
        ("machine_type", "As in CamCraft's machine file (known machines)"),
        ("control", machine.get("post", "")),
        ("feature", loaded["tp"]["feature"]),
        ("tier", graded["tier"]),
        ("evidence", EVIDENCE),
        ("material", loaded["tp"]["material"]),
        ("release", release),
        ("post_hash", post["sha256"]),
        ("tester", tester),
        ("notes", notes),
    ]
    return [(k, v) for k, v in params if v]


def form_link(repo, params):
    """The pre-filled issue link: everything encoded, nothing but the unreserved left as is."""
    url = f"{repo}/issues/new?template=support-report.yml"
    for k, v in params:
        url += "&" + k + "=" + _enc(v)
    return url


def _enc(v):
    keep = set("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~")
    return "".join(c if c in keep else "".join(f"%{b:02X}" for b in c.encode()) for c in v)


def form_body(loaded, post_name, machine, tester, graded, notes, nc_software="", checked=False):
    """The report form body as GitHub renders it from the link (intake.py reads it).

    The two fields a person fills are left as the form leaves them: the NC software
    version (`nc_software`, when not given) and the tick box (unticked unless `checked`).
    """
    filled = {
        "Post": post_name,
        "Machine vendor": machine["vendor"],
        "Machine model": f"{machine['vendor']} | {machine['model']}",
        "Machine type": "As in CamCraft's machine file (known machines)",
        "Control": machine.get("post", ""),
        "Feature": loaded["tp"]["feature"],
        "Tier": graded["tier"],
        "Evidence": EVIDENCE,
        "Material": loaded["tp"]["material"],
        "CamCraft release": loaded["commit"][:12],
        "Post file hash (SHA-256)": loaded["posts"][post_name]["sha256"],
        "Tester": tester,
        "Notes": notes,
        "NC software version": nc_software,
    }
    parts = []
    for label in SECTIONS:
        if label == "Before you send":
            mark = "x" if checked else " "
            parts.append(f"### {label}\n\n- [{mark}] {AGREE}")
            continue
        value = filled.get(label, "")
        parts.append(f"### {label}\n\n{value if value else '_No response_'}")
    return "\n\n".join(parts) + "\n"
