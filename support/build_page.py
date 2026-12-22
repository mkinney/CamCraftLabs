"""Build the static support-tiers page from the data files, locally.

Provenance: our own design, NeoTech/Camcraft#5157 and #5162. One HTML file, no
external request, no cookie, no tracking; the filter is a few lines of inline
script and the page reads without it. This script only builds; the evaluation
site publishes the page (docs/decisions/88-publishing-ok.md).

    python3 -I support/build_page.py [--out site-out/support/index.html]
    python3 -I support/build_page.py --site <site>/support --commit SHA

--site writes the evaluation-site form (CamCraftLabs#88) into a folder: index.html with the
evaluation banner and the build commit, its own style.css and filter.js (no inline style or
script, so the CSP allows only files of the same folder). scripts/site/build.sh runs it.
"""

import argparse
import json
import re
import sys
import tomllib
from html import escape, unescape
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import page_status as ps
import reportlib
import statuslib as st
import supportlib as sl

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts" / "site"))
import sitelib  # noqa: E402  (the banner of the evaluation site)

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


def repo_url():
    """The repository URL of the forms (`repository` of the workspace manifest)."""
    with open(ROOT / "Cargo.toml", "rb") as f:
        return tomllib.load(f)["workspace"]["package"]["repository"].rstrip("/")


def report_data(loaded):
    """The data of the page's four-number report form (CamCraftLabs#105): the four
    measurements with their bands, the tier proposal, the lists and the link target. The
    bands come from `data/support/testpart.toml` through `support/reportlib.py`, so the
    page cannot drift from the data; the comparison itself is the three lines of
    REPORT_JS below, which `drift_tests.rs` keeps equal to the Python grade."""
    tp = loaded["tp"]
    measures = {m["id"]: m for m in tp["measurement"]}
    ordered = [measures[k] for k in reportlib.ORDER]
    return {
        "repo": repo_url(),
        "part": tp["part"],
        "feature": tp["feature"],
        "material": tp["material"],
        "rule": tp["tier"]["rule"],
        "t1": tp["tier"]["all_in_band"],
        "t2": tp["tier"]["any_out_of_band"],
        "release": loaded["commit"][:12],
        "m": [{"id": m["id"], "l": m["label"], "ni": m["nominal_inch"], "bi": m["band_inch"],
               "nm": m["nominal_mm"], "bm": m["band_mm"]} for m in ordered],
        "posts": {name: p["sha256"] for name, p in loaded["posts"].items()},
        # Each machine: its `Vendor | Model` name, the post its file names, its type, and the
        # posts it may pick beyond its own (CamCraftLabs#995: the page filters posts by machine).
        "machines": [[f"{m['vendor']} | {m['model']}", m.get("post", ""), m["type"],
                      sl.post_choices(loaded["machines"], loaded["posts"], m["type"])]
                     for m in sorted(loaded["machines"],
                                     key=lambda m: (m["vendor"].lower(), m["model"].lower()))],
    }


# The report form script: it grades the four numbers against the bands of the page's own
# data (RPD), writes the same Notes text as `support/reportlib.py`, and builds the same
# pre-filled report link. No inline event handler: the listener is attached by id, so the
# evaluation-site CSP (script-src 'self') allows it.
REPORT_JS = """
(function(){var el=document.getElementById('rp');if(!el||typeof RPD==='undefined')return;
var out=document.getElementById('rp-out'),why=document.getElementById('rp-why');
var SHOWALL='Show all posts';
function num(v){var s=v.toFixed(4);s=s.replace(/0+$/,'').replace(/\\.$/,'');return(s===''||s==='-')?'0':s;}
function grade(vals){var units=[],res=[];
for(var i=0;i<4;i++){var m=RPD.m[i],di=Math.abs(vals[i]-m.ni),dm=Math.abs(vals[i]-m.nm);
var u=(di<=dm)?'inch':'mm';if(units.indexOf(u)<0)units.push(u);
var n=(u==='inch')?m.ni:m.nm,b=(u==='inch')?m.bi:m.bm,d=vals[i]-n;
res.push({l:m.l,v:vals[i],n:n,b:b,d:d,inb:Math.abs(d)<=b+1e-9});}
if(units.length!==1)return{error:'the four numbers do not agree on a unit'};
return{units:units[0],res:res};}
function machine(){var sel=document.getElementById('rp-machine').value;
for(var i=0;i<RPD.machines.length;i++){if(RPD.machines[i][0]===sel)return RPD.machines[i];}
return null;}
function allPosts(){var names=Object.keys(RPD.posts);
names.sort(function(a,b){return a.toLowerCase()<b.toLowerCase()?-1:a.toLowerCase()>b.toLowerCase()?1:0;});return names;}
function fillPost(names,selected,empty){var sel=document.getElementById('rp-post');sel.innerHTML='';
var o=document.createElement('option');o.value='';o.textContent=empty;sel.appendChild(o);
for(var i=0;i<names.length;i++){var p=document.createElement('option');p.value=names[i];p.textContent=names[i];
if(names[i]===selected)p.selected=true;sel.appendChild(p);}}
function machineChanged(){var v=document.getElementById('rp-machine').value,m=machine();
if(!v){fillPost([],'','Choose your machine first');why.textContent='';return;}
if(v===OTHER){fillPost(allPosts(),'','Choose your post');
why.textContent='Your machine is not on the list, so its kind is not known: every post is offered. Pick the post you cut with.';return;}
if(m[1]){fillPost([m[1],SHOWALL],m[1],'Choose your post');
why.textContent='The machine file names this post. Keep it, or pick Show all posts if you cut with another on purpose.';return;}
fillPost(m[3],'','Choose your post');
why.textContent='The machine file names no post for this machine: pick the post you cut with.';}
function postChanged(){var m=machine();
if(m&&document.getElementById('rp-post').value===SHOWALL){fillPost(m[3],'','Choose your post');
why.textContent='You may use another post on purpose: pick the post you cut with.';}}
function build(){var vals=[],bad=false;
for(var i=0;i<4;i++){var el2=document.getElementById('rp-'+i);
if(el2.value===''){bad=true;break;}vals.push(parseFloat(el2.value));if(isNaN(vals[i])){bad=true;break;}}
if(bad){out.textContent='Give all four measured numbers, in inches or in millimetres.';return;}
var g=grade(vals);
if(g.error){out.textContent=g.error+'; check the unit of the numbers.';return;}
var u=g.units,outids=[],post=document.getElementById('rp-post').value,mach=machine();
if(!post||post===SHOWALL){out.textContent='Choose your machine and the post you cut with.';return;}
var mname=mach?(mach[0].split(' | ')[1]||mach[0]):'';
var lines=[RPD.part+' support test part, '+u+' program, post '+post+(mname?' on '+mname:'')+'.','Measured with calipers:'];
for(var i=0;i<4;i++){var r=g.res[i];
lines.push('- '+r.l+' '+num(r.v)+' (nominal '+r.n.toFixed(3)+', band +/-'+r.b.toFixed(3)+'): '+(r.inb?'in band':'OUT of band by '+num(Math.abs(r.d))));
if(!r.inb)outids.push(RPD.m[i].id);}
var tier=outids.length?RPD.t2:RPD.t1;
lines.push('The bands propose '+tier+': '+RPD.rule);
var notes=document.getElementById('rp-notes').value.trim().replace(/\\s+/g,' ');
if(notes)lines.push("Reporter's notes: "+notes);
var parts=[['post',post],['vendor',mach?mach[0].split(' | ')[0]:''],['model',mach?mach[0]:''],
['machine_type',mach?"As in CamCraft's machine file (known machines)":""],['control',mach?mach[1]:''],
['feature',RPD.feature],['tier',tier],['evidence','measured-part'],['material',RPD.material],
['release',RPD.release],['post_hash',RPD.posts[post]||''],['notes',lines.join('\\n')]];
var url=RPD.repo+'/issues/new?template=support-report.yml';
parts.forEach(function(p){if(p[1]!=='')url+='&'+p[0]+'='+encodeURIComponent(p[1]);});
out.innerHTML='';
var p1=document.createElement('p');
p1.textContent='The bands propose '+tier+(outids.length?' (out of band: '+outids.join(', ')+').':' Every measurement is in its band.');
var a=document.createElement('a');a.href=url;a.target='_blank';a.rel='noopener';
a.textContent='Open the report form, filled in';
var p2=document.createElement('p');p2.className='muted';
p2.textContent='On GitHub add your handle, the NC software version and the tick box. A person accepts each report: the accepted row goes into the support record through support/intake.py in a pull request. A tier is not a safety certificate.';
out.appendChild(p1);out.appendChild(a);out.appendChild(p2);}
document.getElementById('rp-machine').onchange=machineChanged;
document.getElementById('rp-post').onchange=postChanged;
document.getElementById('rp-go').onclick=build;})();
"""


def report_script(rd):
    """The report form script of one build: the page's data, the Other label, then REPORT_JS."""
    return f"var RPD={json.dumps(rd, ensure_ascii=False)};var OTHER={json.dumps(st.OTHER)};{REPORT_JS}"


def report_section(rd):
    """The four-number report form of the page (CamCraftLabs#105): the same fields the
    Discord /report takes; the script grades and builds the report link, and nothing is
    sent anywhere until the reporter opens the link and submits on GitHub. The machine comes
    first and picks the post (CamCraftLabs#995): nothing is chosen at the start."""
    machine_opts = "".join(f'<option value="{escape(m[0])}">{escape(m[0])}</option>' for m in rd["machines"])
    fields = "".join(
        f'<label>{i + 1}. {escape(m["l"])} <input id="rp-{i}" type="number" step="any" min="0">'
        f'<small>({m["ni"]:.3f} +/-{m["bi"]:.3f} in / {m["nm"]:.3f} +/-{m["bm"]:.3f} mm)</small></label> '
        for i, m in enumerate(rd["m"]))
    return f"""<h2 id="report">Report your machine</h2>
<p>Cut the {escape(rd['part'])} support test part (the generator, the programs and the setup sheet are in
<code>support/testpart/</code> of the Labs repository), measure the four numbers with calipers, and this
form fills the support report for you: the post file hash, the CamCraft release, the evidence and the tier
the tolerance bands give. The page runs the script; nothing is sent anywhere until you open the link and
submit on GitHub.</p>
<div id="rp">
<p><label>Machine <select id="rp-machine"><option value="">Choose your machine</option>{machine_opts}<option value="{escape(st.OTHER)}">{escape(st.OTHER)}</option></select></label>
<label>Post <select id="rp-post"><option value="">Choose your machine first</option></select></label></p>
<p><small id="rp-why"></small></p>
<p>{fields}</p>
<p><label>Notes <textarea id="rp-notes" rows="2" cols="60"></textarea></label></p>
<p><button id="rp-go" type="button">Build the report link</button></p>
<div id="rp-out" role="status"></div>
</div>
"""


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


def build(rows, posts, checks, commit, extra=None, site_commit=None, report=None, date=""):
    """The page. With `site_commit` it is the evaluation-site form: banner, build commit, a link to the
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
    report_js = report_script(report) if report else ""
    if site_commit is None:
        csp = "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'"
        head, top, tail = f"<style>{STYLE}</style>", "", f"<script>{SCRIPT}{ps.SCRIPT}{report_js}</script>"
    else:
        csp = SITE_CSP
        head = '<link rel="stylesheet" href="style.css">'
        top = f'{sitelib.banner(site_commit)}\n<p><a href="../">All tools</a></p>\n'
        tail = '<script src="filter.js"></script>'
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
{report_html}<p>Posts: the {len(posts)} names in <code>BUILTINS</code> of NeoTech/Camcraft at commit <code>{escape(commit[:12])}</code>{f" ({escape(date)})" if date else ""}.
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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(ROOT / "site-out" / "support" / "index.html"))
    ap.add_argument("--data", default=str(DATA))
    ap.add_argument("--site", help="write the evaluation-site form into this folder (needs --commit)")
    ap.add_argument("--commit", help="the Labs build commit that the site banner names")
    args = ap.parse_args()
    if args.site and not (args.commit or "").strip():
        ap.error("--site needs --commit")
    d = Path(args.data)
    commit, posts = sl.load_posts(d / "posts.toml")
    date = sl.camcraft_date(d / "posts.toml")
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
    if problems:
        print("\n".join(str(p) for p in problems), file=sys.stderr)
        raise SystemExit(1)
    extra = (ps.requested_section(candidates) + ps.machines_section(machines, candidates, caps, rows, status_rows, asks, families, types)
             + ps.status_section(status_rows, asks))
    report = report_data(reportlib.load(d))
    html = build(rows, posts, checks, commit, extra, site_commit=args.commit if args.site else None,
                 report=report, date=date)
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
