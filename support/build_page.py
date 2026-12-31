"""Build the static support-tiers page from the data files, locally.

Provenance: our own design, NeoTech/Camcraft#5157 and #5162. One HTML file, no
external request, no cookie, no tracking; the filter is a few lines of inline
script and the page reads without it. This script only builds; the evaluation
site publishes the page (docs/decisions/88-publishing-ok.md).

    python3 -I support/build_page.py [--out site-out/support/index.html]
    python3 -I support/build_page.py --site <site>/support --commit SHA

--site writes the evaluation-site form (CamCraftLabs#88) into a folder: index.html with the
build commit (its own notice stands in the text), its own style.css and filter.js (no inline style or
script, so the CSP allows only files of the same folder). scripts/site/build.sh runs it.
"""

import argparse
import re
import sys
from html import escape, unescape
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import page_status as ps
import reportlib
from report_form import report_data, report_script, report_section
import statuslib as st
import supportlib as sl

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts" / "site"))
import sitelib  # noqa: E402  (the line and the build commit of a page of the evaluation site)

# The evaluation-site form: the site's CSP plus scripts of the same folder (filter.js), as the
# nclint-web page does. No inline script or style.
SITE_CSP = sitelib.CSP.replace("default-src 'none';", "default-src 'none'; script-src 'self';")
DATA = ROOT / "data" / "support"

STYLE = """
body{font:15px/1.45 system-ui,sans-serif;margin:1.5rem auto;max-width:78rem;padding:0 1rem;color:#1b1b1b}
table{border-collapse:collapse;width:100%}th,td{border:1px solid #bbb;padding:.35rem .5rem;vertical-align:top;text-align:left}
th{background:#eee}.notice{border:2px solid #7a4b00;background:#fff4dc;padding:.6rem .8rem;margin:1rem 0}
.tier{font-weight:700;padding:0 .35rem;border-radius:.2rem;border:1px solid #666}
.t-Native,.t-Platinum{background:#d6ecff}.t-Gold{background:#fff0b3}.t-Silver{background:#e6e6e6}
.t-Bronze{background:#f3d9c4}.t-Borked{background:#f6c8c8}.t-Pending{background:#fff}
.sw{background:#f4f4f4}.older{color:#666;text-decoration:line-through}small,.muted{color:#555}
label{margin-right:1rem}details{margin-top:.3rem}.narrow{width:auto}
"""

SCRIPT = """
function filt(){var f=document.getElementById('ff').value,t=document.getElementById('ft').value;
document.querySelectorAll('tr[data-post]').forEach(function(r){
var fs=r.dataset.features.split(' '),ts=r.dataset.tiers.split(' ');
var ok=(!f||fs.indexOf(f)>=0)&&(!t||ts.indexOf(t)>=0);
r.hidden=!ok;});}
document.getElementById('ff').onchange=filt;document.getElementById('ft').onchange=filt;
"""


def badge(tier):
    return f'<span class="tier t-{escape(tier)}">{escape(tier)}</span>'


def check_cell(post, entry):
    parts = []
    for col, label in (("nc_lint", "nc-lint dialect rules"), ("readback", "rs274 read-back")):
        c = (entry or {}).get(col)
        if c is None:
            parts.append(f"<div>{label}: <i>not checked</i></div>")
        else:
            parts.append(f"<div>{label}: <b>{escape(c['state'])}</b><br><small>{escape(c['detail'])}</small></div>")
    n = post["golden_programs"]
    parts.append(f"<div>golden programs in CamCraft: {n if n else '<i>none</i>'}</div>")
    return "".join(parts)


def report_table(rows):
    head = "".join(f"<th>{h}</th>" for h in ("feature", "tier", "evidence", "machine", "control", "NC software",
                                            "release", "post hash", "tester", "notes", ""))
    body = []
    for r in sorted(rows, key=lambda r: (r["feature"].lower(), (r["machine"] or "").lower())):
        older = r.get("older_post", False)
        cls = ' class="older"' if older else ""
        cells = [r["feature"], r["tier"], r["evidence"], r["machine"] or "(control only)", r["control"],
                 r["nc_software"], r["release"], r["post_hash"][:12], r["tester"], r["notes"],
                 "older post: does not set the tier" if older else ""]
        body.append(f"<tr{cls}>" + "".join(f"<td>{escape(c)}</td>" for c in cells) + "</tr>")
    return f"<table><tr>{head}</tr>{''.join(body)}</table>"


def post_row(post, rows, entry):
    name = post["name"]
    mine = [r for r in rows if r["post"] == name]
    lines, features, tiers = [], [], []
    for feat in sl.FEATURES:
        tier, current, older, disagree = sl.tier_for(rows, name, feat)
        if not current and not older:
            continue
        if current:
            features.append(feat)
            tiers.append(tier)
        note = " <small>(reports disagree: the worse tier is shown; both reports are listed)</small>" if disagree else ""
        shown = f"{badge(tier)}" if current else '<small>no current report</small>'
        mats = sl.tiers_by_material(rows, name, feat)
        behind = " <small>(" + escape("; ".join(f"{m}: {t}" for m, t in sorted(mats.items()))) + ")</small>" if mats else ""
        lines.append(f"<div>{escape(feat)}: {shown}{behind}{note}</div>")
    if not any(r for r in mine if not r.get("older_post", False) and r["tier"] != "Pending"):
        tiers.append("Pending")
    if not lines:
        lines = [f"<div>{badge('Pending')} <small>no accepted report</small></div>"]
    cur = sum(1 for r in mine if not r.get("older_post", False))
    old = len(mine) - cur
    reports = f"{cur} current, {old} older post"
    if mine:
        reports += f"<details><summary>show reports</summary>{report_table(mine)}</details>"
    return (f'<tr data-post="{escape(name)}" data-features="{" ".join(features)}" data-tiers="{" ".join(sorted(set(tiers)))}">'
            f"<td><b>{escape(name)}</b><br><small>{escape(post['file'])}</small></td>"
            f"<td>{''.join(lines)}</td><td>{reports}</td>"
            f'<td class="sw">{check_cell(post, entry)}</td></tr>')


def build(rows, posts, checks, commit, extra=None, site_commit=None, report=None, list_date=""):
    """The page. With `site_commit` it is the evaluation-site form: its line of sitelib.LINES, build commit, a link to the
    index, and style.css and filter.js as files beside it (see `site_files`). With `report` (the data of
    `report_data`) it carries the four-number report form (CamCraftLabs#105)."""
    counts = {t: sum(1 for r in rows if r["tier"] == t) for t in sl.TIERS}
    older = sum(1 for r in rows if r.get("older_post", False))
    count_rows = "".join(f"<tr><td>{badge(t)}</td><td>{counts[t]}</td></tr>" for t in sl.TIERS)
    ff = "".join(f'<option value="{f}">{f}</option>' for f in sl.FEATURES)
    ft = "".join(f'<option value="{t}">{t}</option>' for t in sl.TIERS)
    body = "\n".join(post_row(p, rows, checks.get(p["name"])) for p in sorted(posts, key=lambda p: p["name"].lower()))
    extra_html = extra or ""
    report_html = report_section(report) if report else ""
    dated = f" of {escape(list_date)}" if list_date else ""
    report_js = report_script(report) if report else ""
    if site_commit is None:
        csp = "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'"
        head, top, tail = f"<style>{STYLE}</style>", "", f"<script>{SCRIPT}{ps.SCRIPT}{report_js}</script>"
    else:
        csp = SITE_CSP
        head = '<link rel="stylesheet" href="style.css">'
        top = f'{sitelib.banner("support")}<p><a href="../">All tools</a></p>\n'
        tail = f'{sitelib.build_line(site_commit)}\n<script src="filter.js"></script>'
    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="{csp}">
<title>CamCraft post support tiers (prototype)</title>{head}</head><body>
{top}<h1>CamCraft post support tiers <small>(prototype, CamCraftLabs#39)</small></h1>
<div class="notice"><p><b>A tier is not a safety certificate.</b> It says what people reported for one post and one feature.
Check every program in a simulator and with an air cut before you cut a part.
If the output of a post is unsafe, file a bug first: say so in its first line.</p>
<p><b>A software check is not a cut.</b> A golden test, nc-lint or a read-back with another interpreter
never raises a tier. The tier comes only from accepted reports; with no accepted report a post is Pending.</p>
<p><b>A tier counts only for the machine it was reported on.</b> Other machines on the same post stay Pending until they have a report of their own.</p></div>
{report_html}<p>Posts: the {len(posts)} names in <code>BUILTINS</code> of NeoTech/Camcraft at commit <code>{escape(commit[:12])}</code>{dated}.
Platinum, Gold and Native need a measured part; an air cut or a simulator supports Silver at most.
When two current reports disagree, the page shows the worse tier and both reports.
When a post file changes, its older reports stay visible and no longer set the tier.</p>
<h2>Reports per tier</h2>
<table class="narrow"><tr><th>Tier</th><th>Accepted reports</th></tr>{count_rows}</table>
<p class="muted">{len(rows)} accepted reports in all, {older} of them for an older post file.</p>
<h2>Posts</h2>
<p><label>Feature <select id="ff"><option value="">all</option>{ff}</select></label>
<label>Tier <select id="ft"><option value="">all</option>{ft}</select></label>
<small>The filter needs JavaScript. A feature filter lists the posts that have a report for it.</small></p>
<table><tr><th>Post</th><th>Tier by feature</th><th>Reports</th><th class="sw">Software checks (software check, not a cut)</th></tr>
{body}
</table>
{extra_html}
{tail}</body></html>
"""


def site_files(report=None):
    """The files beside the evaluation-site page: {name: text}."""
    report_js = report_script(report) if report else ""
    return {"style.css": STYLE + sitelib.BANNER_CSS, "filter.js": SCRIPT + ps.SCRIPT + report_js}


def missing_names(html, posts):
    """Names of shipped posts that the page does not show (the page must list every one)."""
    return [p["name"] for p in posts if f"<b>{escape(p['name'])}</b>" not in html]


POST_ROW_RE = re.compile(r'<tr data-post="([^"]*)" data-features="[^"]*" data-tiers="([^"]*)">')


def shown_above_pending(html):
    """The posts that the Posts table of the page shows with a tier above Pending (CamCraftLabs#98 item 2)."""
    return sorted((unescape(name) for name, tiers in POST_ROW_RE.findall(html)
                   if any(t in sl.TIER_ORDER for t in tiers.split())), key=str.lower)


def check_data(d):
    """(problems, data) of the data directory: every rule of the support files."""
    commit, posts = sl.load_posts(d / "posts.toml")
    rows = sl.load_rows(d / "support.toml")
    checks = sl.load_checks(d / "software-checks.toml")
    types, caps = st.load_capabilities(d / "capabilities.toml")
    families = st.load_materials(d / "materials.toml")
    _mc, machines = st.load_machines(d / "machines.toml")
    candidates = st.load_candidates(d / "candidates.toml")
    status_rows, asks = st.load_status(d / "status.toml")
    problems = (sl.check_rows(rows, posts) + sl.check_checks(checks, posts) + st.check_capabilities(types, caps)
                + st.check_machines(machines, types, caps, posts) + st.check_candidates(candidates, machines, types, caps)
                + st.check_report_picks(rows, types, caps, families)
                + st.check_status(status_rows, asks, posts, machines, rows, checks, caps, families))
    return problems, (commit, posts, rows, checks, types, caps, families, machines, candidates, status_rows, asks)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(ROOT / "site-out" / "support" / "index.html"))
    ap.add_argument("--data", default=str(DATA))
    ap.add_argument("--site", help="write the evaluation-site form into this folder (needs --commit)")
    ap.add_argument("--commit", help="the Labs build commit that the page names at its end")
    args = ap.parse_args()
    if args.site and not (args.commit or "").strip():
        ap.error("--site needs --commit")
    d = Path(args.data)
    problems, (commit, posts, rows, checks, types, caps, families, machines, candidates, status_rows, asks) = check_data(d)
    if problems:
        print("\n".join(str(p) for p in problems), file=sys.stderr)
        raise SystemExit(1)
    extra = (ps.requested_section(candidates) + ps.machines_section(machines, candidates, caps, rows, status_rows, asks, families, types)
             + ps.status_section(status_rows, asks))
    report = report_data(reportlib.load(d))
    html = build(rows, posts, checks, commit, extra, site_commit=args.commit if args.site else None,
                 report=report, list_date=report["lists"]["posts_date"])
    lost = missing_names(html, posts)
    if lost:
        print(f"the page does not list: {lost}", file=sys.stderr)
        raise SystemExit(1)
    if args.site:
        folder = Path(args.site)
        folder.mkdir(parents=True, exist_ok=True)
        for name, text in site_files(report).items():
            (folder / name).write_text(text, encoding="utf-8")
    out = Path(args.site) / "index.html" if args.site else Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(html, encoding="utf-8")
    print(f"wrote {out}", file=sys.stderr)
    above = shown_above_pending(html)
    print(f"posts above Pending on the page ({len(above)}): {', '.join(above) or 'none'}", file=sys.stderr)
    unreported = sl.posts_above_pending_without_a_report(rows)
    if unreported:
        print(f"  of them, with no row from a report form (CamCraftLabs#98 item 2): {', '.join(unreported)}",
              file=sys.stderr)


if __name__ == "__main__":
    main()
