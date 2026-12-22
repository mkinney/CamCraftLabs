"""The four-number report form of the support page: machine first, then its post.

Provenance: our own design for CamCraftLabs#105 (the form) and CamCraftLabs#995 (machine
first, posts filtered by machine). The machines and their posts are
data/support/machines.toml and posts.toml, made from NeoTech/Camcraft by
support/gen_machines.py and gen_posts.py. Python 3.11+, standard library only.

`offered` is the rule of the post list; REPORT_JS carries the same rule for the page, and a
test runs both on the same cases so the two cannot drift apart.
"""

import json
import tomllib
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OTHER = "Other (type it)"  # the forms' own choice (statuslib.OTHER)
# The kind of work of each machine type of gen_machines.py. A mill-turn does both.
TYPE_KINDS = {"mill (VMC)": ["mill"], "router": ["mill"], "mill-turn": ["lathe", "mill"],
              "lathe": ["lathe"], "wire EDM": ["wire EDM"], "sinker EDM": ["sinker EDM"],
              "plasma": ["plasma"], "laser": ["laser"]}
# A post that names its kind: the words of its name, first match wins. "mill" is last, so a
# more specific word wins (a post named for wire EDM is not offered as a mill post).
NAME_KINDS = [("wire edm", "wire EDM"), ("sinker edm", "sinker EDM"), ("lathe", "lathe"),
              ("plasma", "plasma"), ("laser", "laser"), ("mill", "mill")]


def repo_url():
    """The repository URL of the forms (`repository` of the workspace manifest)."""
    with open(ROOT / "Cargo.toml", "rb") as f:
        return tomllib.load(f)["workspace"]["package"]["repository"].rstrip("/")


def machine_label(m):
    return f"{m['vendor']} | {m['model']}"


def post_kinds(posts, machines):
    """{post name: kinds}: the kinds of the machines whose file names the post, and the kind its
    name says. A post with neither has no known kind and is offered for every machine."""
    out = {}
    for name in posts:
        kinds = {k for m in machines if m.get("post") == name for k in TYPE_KINDS.get(m.get("type"), [])}
        low = name.lower()
        kinds |= next(({kind} for word, kind in NAME_KINDS if word in low), set())
        out[name] = sorted(kinds)
    return out


def report_data(loaded):
    """The data of the page's report form (CamCraftLabs#105, #995): the four measurements with
    their bands, the tier proposal, the lists with their commits and dates, the post of each
    machine and the kinds that filter the posts. The bands come from data/support/testpart.toml
    through support/reportlib.py, so the page cannot drift from the data."""
    tp = loaded["tp"]
    machines = sorted(loaded["machines"], key=lambda m: (m["vendor"].lower(), m["model"].lower()))
    return {
        "repo": repo_url(),
        "part": tp["part"],
        "feature": tp["feature"],
        "material": tp["material"],
        "rule": tp["tier"]["rule"],
        "t1": tp["tier"]["all_in_band"],
        "t2": tp["tier"]["any_out_of_band"],
        "release": loaded["commit"][:12],
        "lists": {"posts": loaded["commit"][:12], "posts_date": loaded.get("posts_date", ""),
                  "machines": loaded.get("machines_commit", "")[:12],
                  "machines_date": loaded.get("machines_date", "")},
        "m": [{"id": m["id"], "l": m["label"], "ni": m["nominal_inch"], "bi": m["band_inch"],
               "nm": m["nominal_mm"], "bm": m["band_mm"]} for m in loaded["measures"]],
        "posts": {name: p["sha256"] for name, p in loaded["posts"].items()},
        "names": sorted(loaded["posts"], key=str.lower),
        "machines": [[machine_label(m), m.get("post", "")] for m in machines],
        "kinds": {machine_label(m): TYPE_KINDS.get(m.get("type"), []) for m in machines},
        "postkinds": post_kinds(loaded["posts"], loaded["machines"]),
    }


def offered(rd, label, show_all):
    """The posts the form offers for one machine choice: (posts, chosen post, why).

    No machine yet, or "Other (type it)": every post. A machine whose file names a shipped
    post: that post only, unless "Show all posts" is ticked. Then, and for a machine with no
    post in the data, every post of the machine's kind (a post of no known kind fits any)."""
    names = rd["names"]
    if label == "":
        return names, "", "Choose your machine first: the post of its machine file is picked for you."
    if label == OTHER:
        return names, "", ("A machine not on the list: every post is offered, because we do not know "
                           "its kind. Pick the post you use, and type the machine in the report form.")
    post = dict(rd["machines"]).get(label, "")
    post = post if post in rd["posts"] else ""
    if post and not show_all:
        return [post], post, "The post of this machine's file. Tick \"Show all posts\" to report another one."
    kinds = rd["kinds"].get(label, [])
    fit = [n for n in names if n == post or not kinds or not rd["postkinds"].get(n)
           or any(k in kinds for k in rd["postkinds"][n])]
    kind = " or ".join(kinds) or "machine"
    if post:
        return fit, post, f"Every post for a {kind}; the post of this machine's file is chosen."
    return fit, "", (f"This machine's file names no shipped post, so every post for a {kind} is "
                     "offered. Pick the post you use.")


# The report form script: the post list of `offered`, the grade of the four numbers against
# the bands of the page's own data (RPD), the same Notes text as support/reportlib.py, and the
# pre-filled report link. A link like ?machine=Vendor%20|%20Model&post=Name opens it with
# them chosen. No inline event handler: listeners are attached by id, so the evaluation-site
# CSP (script-src 'self') allows them. `rpOffered` needs no page, so a test runs it in node.
REPORT_JS = """
function rpOffered(R,label,all){var names=R.names;
if(label==='')return[names,'','Choose your machine first: the post of its machine file is picked for you.'];
if(label===R.other)return[names,'','A machine not on the list: every post is offered, because we do not know its kind. Pick the post you use, and type the machine in the report form.'];
var post='';for(var i=0;i<R.machines.length;i++){if(R.machines[i][0]===label)post=R.machines[i][1];}
if(!(post in R.posts))post='';
if(post&&!all)return[[post],post,'The post of this machine\\'s file. Tick "Show all posts" to report another one.'];
var kinds=R.kinds[label]||[],fit=[];
names.forEach(function(n){var pk=R.postkinds[n]||[];
if(n===post||!kinds.length||!pk.length||pk.some(function(k){return kinds.indexOf(k)>=0;}))fit.push(n);});
var kind=kinds.join(' or ')||'machine';
if(post)return[fit,post,'Every post for a '+kind+'; the post of this machine\\'s file is chosen.'];
return[fit,'','This machine\\'s file names no shipped post, so every post for a '+kind+' is offered. Pick the post you use.'];}
(function(){if(typeof document==='undefined')return;var el=document.getElementById('rp');if(!el||typeof RPD==='undefined')return;
var out=document.getElementById('rp-out'),ms=document.getElementById('rp-machine'),ps=document.getElementById('rp-post'),
all=document.getElementById('rp-all'),why=document.getElementById('rp-why');
function posts(keep){var o=rpOffered(RPD,ms.value,all.checked),want=keep||o[1];ps.innerHTML='';
var list=o[1]?o[0]:[''].concat(o[0]);
list.forEach(function(n){var op=document.createElement('option');op.value=n;op.textContent=n||'Choose the post you used';ps.appendChild(op);});
ps.value=(o[0].indexOf(want)>=0)?want:o[1];why.textContent=o[2];}
ms.onchange=function(){all.checked=false;posts('');};all.onchange=function(){posts(ps.value);};
var q=new URLSearchParams(window.location.search),qm=q.get('machine')||'',qp=q.get('post')||'';
if(qm){for(var i=0;i<ms.options.length;i++){var v=ms.options[i].value;
if(v===qm||v.split(' | ')[1]===qm){ms.value=v;break;}}}
posts('');if(qp&&ps.value!==qp){all.checked=true;posts(qp);}
function num(v){var s=v.toFixed(4);s=s.replace(/0+$/,'').replace(/\\.$/,'');return(s===''||s==='-')?'0':s;}
function grade(vals){var units=[],res=[];
for(var i=0;i<4;i++){var m=RPD.m[i],di=Math.abs(vals[i]-m.ni),dm=Math.abs(vals[i]-m.nm);
var u=(di<=dm)?'inch':'mm';if(units.indexOf(u)<0)units.push(u);
var n=(u==='inch')?m.ni:m.nm,b=(u==='inch')?m.bi:m.bm,d=vals[i]-n;
res.push({l:m.l,v:vals[i],n:n,b:b,d:d,inb:Math.abs(d)<=b+1e-9});}
if(units.length!==1)return{error:'the four numbers do not agree on a unit'};
return{units:units[0],res:res};}
function machine(){var sel=ms.value;if(sel===RPD.other)return[RPD.other,''];
for(var i=0;i<RPD.machines.length;i++){if(RPD.machines[i][0]===sel)return RPD.machines[i];}
return['',''];}
function build(){var vals=[],bad=false,mach=machine(),post=ps.value;
if(!mach[0]){out.textContent='Choose your machine, or "Other (type it)".';return;}
if(!post){out.textContent='Choose the post you used.';return;}
for(var i=0;i<4;i++){var el2=document.getElementById('rp-'+i);
if(el2.value===''){bad=true;break;}vals.push(parseFloat(el2.value));if(isNaN(vals[i])){bad=true;break;}}
if(bad){out.textContent='Give all four measured numbers, in inches or in millimetres.';return;}
var g=grade(vals);
if(g.error){out.textContent=g.error+'; check the unit of the numbers.';return;}
var u=g.units,outids=[],other=(mach[0]===RPD.other);
var on=other?'a machine not on the list':(mach[0].split(' | ')[1]||mach[0]);
var lines=[RPD.part+' support test part, '+u+' program, post '+post+' on '+on+'.','Measured with calipers:'];
for(var i=0;i<4;i++){var r=g.res[i];
lines.push('- '+r.l+' '+num(r.v)+' (nominal '+r.n.toFixed(3)+', band +/-'+r.b.toFixed(3)+'): '+(r.inb?'in band':'OUT of band by '+num(Math.abs(r.d))));
if(!r.inb)outids.push(RPD.m[i].id);}
var tier=outids.length?RPD.t2:RPD.t1;
lines.push('The bands propose '+tier+': '+RPD.rule);
var notes=document.getElementById('rp-notes').value.trim().replace(/\\s+/g,' ');
if(notes)lines.push("Reporter's notes: "+notes);
var parts=other?[['post',post],['vendor',RPD.other],['model',RPD.other]]:
[['post',post],['vendor',mach[0].split(' | ')[0]],['model',mach[0]],
['machine_type',"As in CamCraft's machine file (known machines)"],['control',mach[1]]];
parts=parts.concat([['feature',RPD.feature],['tier',tier],['evidence','measured-part'],['material',RPD.material],
['release',RPD.release],['post_hash',RPD.posts[post]||''],['notes',lines.join('\\n')]]);
var url=RPD.repo+'/issues/new?template=support-report.yml';
parts.forEach(function(p){if(p[1]!=='')url+='&'+p[0]+'='+encodeURIComponent(p[1]);});
out.innerHTML='';
var p1=document.createElement('p');
p1.textContent='The bands propose '+tier+(outids.length?' (out of band: '+outids.join(', ')+').':' Every measurement is in its band.');
var a=document.createElement('a');a.href=url;a.target='_blank';a.rel='noopener';
a.textContent='Open the report form, filled in';
var p2=document.createElement('p');p2.className='muted';
p2.textContent=(other?'On GitHub type your machine under "Vendor and model not on the lists", its type and its control. ':'')+'On GitHub add your handle, the NC software version and the tick box. A person accepts each report: the accepted row goes into the support record through support/intake.py in a pull request. A tier is not a safety certificate.';
out.appendChild(p1);out.appendChild(a);out.appendChild(p2);}
document.getElementById('rp-go').onclick=build;})();
"""


def report_script(rd):
    """The report form script of one build: the page's data, then REPORT_JS."""
    return f"var RPD={json.dumps(dict(rd, other=OTHER), ensure_ascii=False)};{REPORT_JS}"


def lists_line(rd):
    """Where the page's lists come from, with their dates (CamCraftLabs#995)."""
    li = rd["lists"]
    return (f"Lists: the posts of CamCraft <code>{escape(li['posts'])}</code> of "
            f"{escape(li['posts_date'] or 'an unrecorded date')}, the machines of "
            f"<code>{escape(li['machines'])}</code> of {escape(li['machines_date'] or 'an unrecorded date')}.")


def report_section(rd):
    """The four-number report form of the page (CamCraftLabs#105): the same fields the
    Discord /report takes; machine first, then its post (CamCraftLabs#995). The script grades
    and builds the report link; nothing is sent anywhere until the reporter opens the link and
    submits on GitHub. Without the script every post is listed."""
    post_opts = "".join(f'<option value="{escape(n)}">{escape(n)}</option>' for n in rd["names"])
    machine_opts = "".join(f'<option value="{escape(opt)}">{escape(opt)}</option>'
                           for opt, _ in rd["machines"])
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
<p><label>Machine <select id="rp-machine"><option value="">Choose your machine</option>{machine_opts}<option value="{escape(OTHER)}">{escape(OTHER)}</option></select></label>
<label>Post <select id="rp-post"><option value="">Choose your machine first</option>{post_opts}</select></label>
<label><input id="rp-all" type="checkbox"> Show all posts</label></p>
<p id="rp-why" class="muted">Choose your machine first: the post of its machine file is picked for you.</p>
<p class="muted">{lists_line(rd)}</p>
<p>{fields}</p>
<p><label>Notes <textarea id="rp-notes" rows="2" cols="60"></textarea></label></p>
<p><button id="rp-go" type="button">Build the report link</button></p>
<div id="rp-out" role="status"></div>
</div>
"""
