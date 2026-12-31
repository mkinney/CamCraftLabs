"""Support status: machines, capabilities, materials, candidates, stages and help asks.

Provenance: our own design for CamCraftLabs#40, built on the support-tiers data of
CamCraftLabs#39 (NeoTech/Camcraft#5157, #5162). Python 3.11+, standard library only.
Nothing here is read from other CAM software.
"""

import difflib
import re
import tomllib
from pathlib import Path

import supportlib as sl
from supportlib import Problem

OTHER = "Other (type it)"
FILE_TYPE = "As in CamCraft's machine file (known machines)"
GENERIC = "Generic"
STAGES = ["no post", "post exists", "software checks pass", "read-back on a simulator", "air cut", "measured part"]
EVIDENCE_STAGE = {"simulator": "read-back on a simulator", "air-cut": "air cut", "measured-part": "measured part"}
ASK_TYPES = ["air-cut", "measured-part", "control-check", "machine-data", "manual-pages", "review"]
ASK_FIELDS = ["we_send", "we_need", "time", "safety"]
CUTTING_ASKS = ("air-cut", "measured-part")
OPEN_ISSUE_RE = re.compile(r"(CamCraftLabs|NeoTech/Camcraft)#\d+")
# What a status row must say when the data shows it (a person may add more).
M_NO_REPORT = "no accepted report from a real control"
M_NO_MACHINE = "no machine file"
M_NO_GOLDEN = "no golden program"
M_NO_LINT = "no nc-lint result"
M_NO_READBACK = "no read-back result"


def _load(path):
    with open(path, "rb") as f:
        return tomllib.load(f)


def load_machines(path):
    d = _load(path)
    return d["camcraft_commit"], list(d.get("machine", []))


def load_capabilities(path):
    d = _load(path)
    return list(d["types"]), list(d.get("capability", []))


def load_materials(path):
    return list(_load(path).get("family", []))


def load_candidates(path):
    return list(_load(path).get("candidate", []))


def load_status(path):
    d = _load(path)
    return list(d.get("status", [])), list(d.get("ask", []))


def material_options(families):
    return [f"{f['name']}: {g}" for f in families for g in f["grades"]]


def vendors(machines):
    return sorted({m["vendor"] for m in machines}, key=str.lower)


def model_options(machines):
    """`Vendor | Model` for every machine: a form drop-down cannot depend on another one."""
    return [f"{m['vendor']} | {m['model']}" for m in sorted(machines, key=lambda m: (m["vendor"].lower(), m["model"].lower()))]


def controls(posts, ncfacts_dir):
    """The controls that the posts support: the post names and the ncfacts control ids."""
    names = {p["name"].lower(): p["name"] for p in posts}  # a post name wins over an ncfacts id that differs in case
    for stem in sorted(Path(p).stem for p in Path(ncfacts_dir).glob("*.jsonl")):
        names.setdefault(stem.lower(), stem)
    return sorted(names.values(), key=lambda n: (n.lower(), n))


def machine_name(vendor, model):
    """How a report names its machine: the model, with the vendor in front unless it already starts with it."""
    if vendor in ("", GENERIC) or model.lower().startswith(vendor.lower()):
        return model
    return f"{vendor} {model}"


def _norm(text):
    return re.sub(r"[^a-z0-9]+", " ", text.lower()).strip()


def suggest(known, typed, n=3):
    """The nearest known names to a typed one: catches spelling variants such as `Tormach PCNC 770M`."""
    by_norm = {}
    for name in known:
        by_norm.setdefault(_norm(name), name)
    close = difflib.get_close_matches(_norm(typed), list(by_norm), n=n, cutoff=0.6)
    return [by_norm[c] for c in close]


def check_capabilities(types, caps):
    out = []
    for c in caps:
        n = c.get("name", "?")
        has_feature, no_test = "feature" in c, c.get("no_test_yet") is True
        if has_feature == no_test:
            out.append(Problem("capability", n, "needs exactly one of: a feature of #5162, or no_test_yet = true"))
        if has_feature and c["feature"] not in sl.FEATURES:
            out.append(Problem("capability", n, f"feature {c['feature']!r} is not a feature of the support rows"))
    if len({c["name"] for c in caps}) != len(caps):
        out.append(Problem("capability", "list", "a capability name appears twice"))
    if len(set(types)) != len(types):
        out.append(Problem("capability", "types", "a machine type appears twice"))
    return out


def check_machines(machines, types, caps, posts):
    names, post_names = {c["name"] for c in caps}, {p["name"] for p in posts}
    out = []
    for m in machines:
        w = m.get("file", "?")
        if m.get("type") not in types:
            out.append(Problem("machine", w, f"type {m.get('type')!r} is not a machine type"))
        for c in m.get("capabilities", []):
            if c not in names:
                out.append(Problem("machine", w, f"capability {c!r} is not in capabilities.toml"))
        if m.get("post", "") and m["post"] not in post_names:
            out.append(Problem("machine", w, f"post {m['post']!r} is not a shipped post"))
    if len({(m["vendor"], m["model"]) for m in machines}) != len(machines):
        out.append(Problem("machine", "list", "a vendor and model appear twice"))
    return out


def known_machine(machines, vendor, model_choice):
    """The machine for a `Vendor | Model` pick, or None."""
    for m in machines:
        if f"{m['vendor']} | {m['model']}" == model_choice and m["vendor"] == vendor:
            return m
    return None


def check_candidates(cands, machines, types, caps):
    names = {c["name"] for c in caps}
    known = {(_norm(m["vendor"]), _norm(m["model"])) for m in machines}
    out = []
    for c in cands:
        w = f"{c.get('vendor', '?')} {c.get('model', '?')}"
        for k in ("vendor", "model", "control", "type", "status", "issues", "capabilities"):
            if k not in c:
                out.append(Problem("candidate", w, f"missing {k}"))
        if out and out[-1].where == w:
            continue
        if c["status"] not in ("open", "accepted", "merged"):
            out.append(Problem("candidate", w, "status must be open, accepted or merged"))
        if c["status"] == "merged" and not c.get("merged_into"):
            out.append(Problem("candidate", w, "a merged candidate names `merged_into`"))
        if c["status"] == "open" and (_norm(c["vendor"]), _norm(c["model"])) in known:
            out.append(Problem("candidate", w, "this machine is on the list: merge the candidate"))
        if c["type"] != OTHER and not c["type"].startswith("other: ") and c["type"] not in types:
            out.append(Problem("candidate", w, f"type {c['type']!r} is not a machine type"))
        out += [Problem("candidate", w, f"capability {x!r} is not in capabilities.toml")
                for x in c["capabilities"] if x not in names and not x.startswith("other: ")]
        if not c["issues"] or not all(OPEN_ISSUE_RE.fullmatch(i) for i in c["issues"]):
            out.append(Problem("candidate", w, "issues must be a list of references like CamCraftLabs#N"))
    return out


def register_candidate(cands, entry, issue):
    """Return a new candidate list with `entry` counted once for `issue` (an `Org#N` reference).

    The same vendor, model and control (case and punctuation ignored) is one candidate.
    """
    new = [dict(c) for c in cands]
    key = (_norm(entry["vendor"]), _norm(entry["model"]), _norm(entry["control"]))
    for c in new:
        if (_norm(c["vendor"]), _norm(c["model"]), _norm(c["control"])) == key:
            if issue not in c["issues"]:
                c["issues"] = c["issues"] + [issue]
            return new
    new.append({**entry, "status": "open", "issues": [issue]})
    return new


def candidate_toml(cands):
    import json
    lines = ["# Machines that users report and CamCraft has no machine file for (CamCraftLabs#40).",
             "# One row for each vendor, model and control; `issues` lists the reports or offers that name it",
             "# (the count of them is the number of requests). A person accepts a candidate into the lists",
             "# (status = \"accepted\", when the machine file lands in CamCraft it moves to machines.toml) or merges it",
             "# with a known name (status = \"merged\", merged_into = \"<known model>\"). No names of people here.",
             "", "schema = 1", ""]
    for c in sorted(cands, key=lambda c: (-len(c["issues"]), c["vendor"].lower(), c["model"].lower())):
        lines += ["[[candidate]]"]
        for k in ("vendor", "model", "control", "type", "capabilities", "status", "merged_into", "issues"):
            if k in c:
                lines.append(f"{k} = {json.dumps(c[k], ensure_ascii=False)}")
        lines.append("")
    return "\n".join(lines)


def software_stage(entry):
    """The stage that the software checks give: `software checks pass` only when every recorded check passes."""
    states = [entry[col]["state"] for col in ("nc_lint", "readback") if entry and col in entry]
    return "software checks pass" if states and all(s == "pass" for s in states) else "post exists"


def computed_stage(post, rows, checks):
    """The highest stage that the data shows for a post: software checks, then the evidence of current reports."""
    best = software_stage(checks.get(post))
    for r in rows:
        if r["post"] == post and not r.get("older_post", False) and r["tier"] != "Pending":
            s = EVIDENCE_STAGE[r["evidence"]]
            if STAGES.index(s) > STAGES.index(best):
                best = s
    return best


def derived_missing(post, posts, machines, rows, checks):
    """The items that the data itself shows missing; a status row must list each."""
    name = post["name"]
    out = []
    if not any(r["post"] == name and not r.get("older_post", False) for r in rows):
        out.append(M_NO_REPORT)
    if not any(m.get("post") == name for m in machines):
        out.append(M_NO_MACHINE)
    if post["golden_programs"] == 0:
        out.append(M_NO_GOLDEN)
    e = checks.get(name) or {}
    if "nc_lint" not in e:
        out.append(M_NO_LINT)
    if "readback" not in e:
        out.append(M_NO_READBACK)
    return out


def check_status(status, asks, posts, machines, rows, checks, caps, families):
    """Every post has one status row; every ask has what we send, what we need, the time and the safety note."""
    out = []
    by_post = {p["name"]: p for p in posts}
    seen = [s.get("post") for s in status]
    for name in by_post:
        if name not in seen:
            out.append(Problem("status-missing", name, "a shipped post has no status row"))
    for name in {n for n in seen if seen.count(n) > 1}:
        out.append(Problem("status", name, "two status rows for one post"))
    cap_names = {c["name"] for c in caps}
    grades = set(material_options(families)) | {f["name"] for f in families}
    for s in status:
        w = s.get("post", "?")
        if w not in by_post:
            out.append(Problem("status", w, "not a shipped post"))
            continue
        for k in ("stage", "missing", "open_issues", "last_update", "release"):
            if k not in s:
                out.append(Problem("status", w, f"missing {k}"))
        if any(k not in s for k in ("stage", "missing", "open_issues", "last_update", "release")):
            continue
        if s["stage"] not in STAGES:
            out.append(Problem("status", w, f"stage {s['stage']!r} is not one of {STAGES}"))
        elif s["stage"] != computed_stage(w, rows, checks):
            out.append(Problem("stage-mismatch", w, f"stage is {s['stage']!r} but the data shows "
                               f"{computed_stage(w, rows, checks)!r}: update the status row"))
        shown = derived_missing(by_post[w], posts, machines, rows, checks)
        for item in shown:
            if item not in s["missing"]:
                out.append(Problem("missing-item", w, f"the data shows {item!r}; the status row must list it"))
        for item in (M_NO_REPORT, M_NO_MACHINE, M_NO_GOLDEN, M_NO_LINT, M_NO_READBACK):
            if item in s["missing"] and item not in shown:  # it is there now (CamCraftLabs#1615)
                out.append(Problem("missing-item", w, f"the status row lists {item!r}, but the data has it"))
        if not all(isinstance(i, str) and OPEN_ISSUE_RE.fullmatch(i) for i in s["open_issues"]):
            out.append(Problem("status", w, "open_issues are references like CamCraftLabs#N or NeoTech/Camcraft#N"))
        if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", s["last_update"]):
            out.append(Problem("status", w, "last_update is a date, YYYY-MM-DD"))
        if not s["release"].strip():
            out.append(Problem("status", w, "release must not be empty"))
        if not any(a.get("post") == w for a in asks):
            out.append(Problem("status", w, "every post has at least one help ask"))
    ids = [a.get("id") for a in asks]
    for a in asks:
        w = f"ask {a.get('id', '?')}"
        if not a.get("id") or ids.count(a["id"]) > 1:
            out.append(Problem("ask", w, "an ask needs a unique id"))
        if a.get("post") not in by_post:
            out.append(Problem("ask", w, "post is not a shipped post"))
        if a.get("type") not in ASK_TYPES:
            out.append(Problem("ask", w, f"type must be one of {ASK_TYPES}"))
        for k in ["who"] + ASK_FIELDS:
            if not str(a.get(k, "")).strip():
                out.append(Problem("ask", w, f"{k} must not be empty"))
        if a.get("type") in CUTTING_ASKS and "air cut" not in str(a.get("safety", "")).lower():
            out.append(Problem("ask", w, "the safety note of a cutting ask names the air cut first"))
        if a.get("status", "open") not in ("open", "closed"):
            out.append(Problem("ask", w, "status must be open or closed"))
        if "capability" in a and a["capability"] not in cap_names:
            out.append(Problem("ask", w, f"capability {a['capability']!r} is not in capabilities.toml"))
        if "material" in a and a["material"] not in grades:
            out.append(Problem("ask", w, f"material {a['material']!r} is not in materials.toml"))
        if any(x in str(a) for x in ("@", "http://", "https://")):
            out.append(Problem("ask", w, "an ask holds no address or link: the sender adds how to reply"))
    return out


def check_report_picks(rows, types, caps, families):
    """The machine type, capabilities and materials of report rows come from the lists, or are `other: <text>`."""
    names, grades = {c["name"] for c in caps}, set(material_options(families))
    out = []
    for i, r in enumerate(rows):
        w = f"report #{i + 1} ({r.get('post', '?')} / {r.get('feature', '?')})"
        t = r.get("machine_type")
        if t is not None and t not in types and not t.startswith("other: "):
            out.append(Problem("bad-value", w, f"machine_type {t!r} is not a machine type"))
        out += [Problem("bad-value", w, f"capability {c!r} is not in capabilities.toml")
                for c in r.get("capabilities", []) if c not in names and not c.startswith("other: ")]
        out += [Problem("bad-value", w, f"material {m!r} is not in materials.toml")
                for m in r.get("materials", []) if m not in grades and not m.startswith("other: ")]
    return out
