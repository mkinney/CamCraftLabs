"""The status and machine parts of the static support page (CamCraftLabs#40).

Provenance: our own design. Plain HTML strings, standard library only; every value from the
data files goes through `html.escape`. No external request, no cookie, no tracking.
"""

from html import escape

import statuslib as st
import supportlib as sl

SCRIPT = """
function mfilt(){var g=function(i){return document.getElementById(i).value;};
var need=Array.prototype.filter.call(document.querySelectorAll('#mcaps input'),function(c){return c.checked;}).map(function(c){return c.value;});
var helpOnly=document.getElementById('mhelp').checked;
document.querySelectorAll('tr[data-machine]').forEach(function(r){var d=r.dataset;
var caps=d.caps.split('|'),tiers=d.tiers.split('|'),mats=d.materials.split('|');
var ok=(!g('mtype')||d.type===g('mtype'))&&(!g('mvendor')||d.vendor===g('mvendor'))&&(!g('mcontrol')||d.control===g('mcontrol'))
&&(!g('mtier')||tiers.indexOf(g('mtier'))>=0)&&(!g('mstage')||d.stage===g('mstage'))
&&(!g('mmat')||mats.some(function(m){return m===g('mmat')||m.indexOf(g('mmat')+':')===0;}))
&&need.every(function(c){return caps.indexOf(c)>=0;})&&(!helpOnly||Number(d.asks)>0);
r.hidden=!ok;});}
document.querySelectorAll('#mfilters select,#mfilters input').forEach(function(e){e.onchange=mfilt;});
"""


def _options(values):
    return "".join(f'<option value="{escape(v)}">{escape(v)}</option>' for v in values)


def capability_cell(cap, post, rows):
    """One capability of a machine: its tier from the rows of the mapped feature, with the materials behind it."""
    if cap.get("no_test_yet"):
        return f"<div>{escape(cap['name'])}: <small>no test yet</small></div>"
    by_mat = sl.tiers_by_material(rows, post, cap["feature"])
    if not by_mat:
        return f"<div>{escape(cap['name'])}: <small>Pending (feature {escape(cap['feature'])})</small></div>"
    tiers = {}
    for mat, tier in by_mat.items():
        tiers.setdefault(tier, []).append(mat)
    parts = [f"<span class=\"tier t-{escape(t)}\">{escape(t)}</span> {escape(', '.join(sorted(m)))}"
             for t, m in sorted(tiers.items(), key=lambda kv: -sl.TIER_ORDER.index(kv[0]))]
    return f"<div>{escape(cap['name'])}: {'; '.join(parts)}</div>"


def untested_families(rows, post, families):
    done = {m.split(":")[0] for r in rows if r["post"] == post and not r.get("older_post", False)
            for m in r.get("materials", [])}
    return [f["name"] for f in families if f["name"] not in done]


def machine_row(m, caps, rows, status, asks, families, candidate=False):
    post = m.get("post", "")
    # A tier counts only for the machine the report names (owner decision 2026-12-07), not for the post.
    # The same name intake writes (st.machine_name), plus the bare model.
    names = {m["model"], st.machine_name(m["vendor"], m["model"])}
    rows = [r for r in rows if r.get("machine") in names]
    by_name = {c["name"]: c for c in caps}
    have = [c for c in m["capabilities"] if c in by_name]
    other = [c for c in m["capabilities"] if c not in by_name]
    tiers = sorted({t for c in have if "feature" in by_name[c]
                    for t in sl.tiers_by_material(rows, post, by_name[c]["feature"]).values()}) or ["Pending"]
    mats = sorted({mat for r in rows if r["post"] == post and not r.get("older_post", False) for mat in r.get("materials", [])})
    stage = (status.get(post) or {}).get("stage", "no post") if post else "no post"
    n_asks = sum(1 for a in asks if a["post"] == post and a.get("status", "open") == "open") if post else 0
    cells = "".join(capability_cell(by_name[c], post, rows) for c in have)
    cells += "".join(f"<div>{escape(c)}</div>" for c in other)
    if mats and have:
        cells += f"<div><small>not tested in: {escape(', '.join(untested_families(rows, post, families)))}</small></div>"
    if m.get("unconfirmed"):
        cells += f"<div><small>to confirm: {escape('; '.join(m['unconfirmed']))}</small></div>"
    name = f"{m['vendor']} | {m['model']}" if not candidate else f"{m['vendor']} {m['model']}".strip()
    kind = "candidate (no machine file yet)" if candidate else escape(m.get("file", ""))
    attrs = (f'data-machine="{escape(name)}" data-type="{escape(m["type"])}" data-vendor="{escape(m["vendor"])}" '
             f'data-control="{escape(post or m.get("control", ""))}" data-caps="{escape("|".join(m["capabilities"]))}" '
             f'data-tiers="{escape("|".join(tiers))}" data-stage="{escape(stage)}" data-materials="{escape("|".join(mats))}" '
             f'data-asks="{n_asks}"')
    rpm = f"{m['max_rpm']:g} rpm" if m.get("max_rpm") else ""
    trav = ", ".join(f"{k} {v:g}" for k, v in sorted(m.get("travels_mm", {}).items()))
    return (f"<tr {attrs}><td><b>{escape(m['vendor'])}</b><br>{escape(m['model'])}<br><small>{kind}</small></td>"
            f"<td>{escape(m['type'])}</td><td>{escape(post or m.get('control', '') or '(none)')}</td>"
            f"<td>{cells}<small>{escape(rpm)} {escape(trav and 'travels mm: ' + trav)}</small></td>"
            f"<td>{escape(stage)}</td><td>{n_asks}</td></tr>")


def machines_section(machines, candidates, caps, rows, status_rows, asks, families, types):
    status = {s["post"]: s for s in status_rows}
    vendors = sorted({m["vendor"] for m in machines} | {c["vendor"] for c in candidates if c["vendor"]}, key=str.lower)
    controls = sorted({m.get("post", "") for m in machines if m.get("post")} | {c["control"] for c in candidates}, key=str.lower)
    all_mats = [f["name"] for f in families] + st.material_options(families)
    head = "".join(f"<th>{h}</th>" for h in ("Machine", "Type", "Control (post)", "Capabilities, tier and materials",
                                             "Stage", "Open asks"))
    # Listed machines and open candidates are mixed, alphabetical by vendor then model (owner request 2026-12-07).
    entries = [(m, False) for m in machines] + [({**c, "post": ""}, True) for c in candidates if c["status"] == "open"]
    entries.sort(key=lambda e: (e[0]["vendor"].lower(), e[0]["model"].lower()))
    body = [machine_row(m, caps, rows, status, asks, families, candidate=cand) for m, cand in entries]
    boxes = "".join(f'<label><input type="checkbox" value="{escape(c["name"])}"> {escape(c["name"])}</label> ' for c in caps)
    selects = "".join(f'<label>{lab} <select id="{i}"><option value="">all</option>{_options(opts)}</select></label> '
                      for lab, i, opts in (("Type", "mtype", types), ("Vendor", "mvendor", vendors),
                                           ("Control", "mcontrol", controls), ("Tier", "mtier", sl.TIERS),
                                           ("Stage", "mstage", st.STAGES), ("Material", "mmat", all_mats)))
    return (f"<h2>Machines</h2><p>Each machine shows its type and capabilities (from CamCraft's machine file, or as a user "
            f"reported it). A capability's tier is the tier of its feature for the machine's post, with the materials behind it: "
            f"a tier on one material does not prove another. A tier counts only for the machine the report was made on, not for every machine on the same post; a machine with no report of its own stays Pending. A machine that is not on the list is a candidate.</p>"
            f'<div id="mfilters"><p>{selects}</p><p id="mcaps"><b>Capabilities (all checked)</b> {boxes}</p>'
            f'<p><label><input type="checkbox" id="mhelp"> has open help asks</label>'
            f" <small>The filters need JavaScript.</small></p></div>"
            f"<table><tr>{head}</tr>{''.join(body)}</table>")


def requested_section(candidates):
    open_c = sorted((c for c in candidates if c["status"] == "open"),
                    key=lambda c: (c["vendor"].lower(), c["model"].lower()))  # alphabetical, not by count (owner request 2026-12-07)
    if not open_c:
        return ("<h2>Most requested machines that we do not support yet</h2>"
                "<p>None yet. A machine that a user types into a report or an offer lands here.</p>")
    rows = "".join(f"<tr><td>{escape(c['vendor'])} {escape(c['model'])}</td><td>{escape(c['type'])}</td>"
                   f"<td>{escape(c['control'])}</td><td>{len(c['issues'])}</td></tr>" for c in open_c)
    return ("<h2>Most requested machines that we do not support yet</h2>"
            f"<table class=\"narrow\"><tr><th>Machine</th><th>Type</th><th>Control</th><th>Requests</th></tr>{rows}</table>")


def status_section(status_rows, asks):
    def ask_line(a):
        return (f"<li><b>{escape(a['type'])}</b>: {escape(a['who'])}<br><small>We send: {escape(a['we_send'])}. "
                f"We need: {escape(a['we_need'])}. Time: {escape(a['time'])}. Safety: {escape(a['safety'])}</small></li>")
    body = []
    for s in sorted(status_rows, key=lambda s: s["post"].lower()):
        mine = [a for a in asks if a["post"] == s["post"] and a.get("status", "open") == "open"]
        miss = "".join(f"<li>{escape(x)}</li>" for x in s["missing"]) or "<li>nothing listed</li>"
        issues = ", ".join(escape(i) for i in s["open_issues"]) or "none listed"
        help_ = (f"<details><summary>{len(mine)} open ask(s): how you can help</summary><ul>"
                 f"{''.join(ask_line(a) for a in mine)}</ul></details>") if mine else "none"
        body.append(f"<tr><td><b>{escape(s['post'])}</b></td><td>{escape(s['stage'])}</td><td><ul>{miss}</ul></td>"
                    f"<td>{issues}</td><td>{help_}</td><td>{escape(s['last_update'])}<br><small>{escape(s['release'])}</small></td></tr>")
    head = "".join(f"<th>{h}</th>" for h in ("Post", "Stage", "What is missing", "Open issues", "How you can help", "Last update"))
    return ("<h2>Status and how you can help</h2><p>Stages, from first to last: " + escape(", ".join(st.STAGES)) +
            ". An ask says what we send, what we need back, how long it takes and what to watch for. A first run is always an air cut, "
            "never on a part that matters. Nothing is sent to you; the owner sends an ask by hand.</p>"
            f"<table><tr>{head}</tr>{''.join(body)}</table>")
