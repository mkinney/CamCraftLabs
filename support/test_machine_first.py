"""Tests of the report form's machine-first post list (CamCraftLabs#995).

Provenance: our own tests. The rule is support/report_form.py `offered`; the page carries it
in REPORT_JS, and the node tests run that script on the same cases (skipped without node).
"""

import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import refresh  # noqa: E402
import report_form as rf  # noqa: E402
import reportlib  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
TORMACH = "Tormach | Tormach 770MX"
NODE = shutil.which("node")


def data():
    return rf.report_data(reportlib.load(DATA))


def no_post_machine(rd):
    return next(label for label, post in rd["machines"] if post == "" and rd["kinds"][label] == ["mill"])


class OfferedTests(unittest.TestCase):
    def test_a_machine_with_a_post_offers_that_post_only(self):
        posts, chosen, why = rf.offered(data(), TORMACH, False)
        self.assertEqual((posts, chosen), (["Tormach PathPilot"], "Tormach PathPilot"))
        self.assertIn("Show all posts", why)

    def test_show_all_offers_the_posts_of_the_machines_kind_only(self):
        rd = data()
        posts, chosen, _ = rf.offered(rd, TORMACH, True)
        self.assertEqual(chosen, "Tormach PathPilot")
        self.assertIn("Fanuc", posts)
        self.assertIn("Tormach PathPilot", posts)
        for other_kind in ("Generic ISO Wire EDM", "Sinker EDM (ISO)", "Fanuc Lathe",
                           "Tormach PathPilot Plasma", "Grbl 1.1 Laser"):
            self.assertNotIn(other_kind, posts)
        self.assertLess(len(posts), len(rd["names"]))

    def test_a_machine_with_no_post_offers_every_post_of_its_kind_and_says_why(self):
        rd = data()
        posts, chosen, why = rf.offered(rd, no_post_machine(rd), False)
        self.assertEqual(chosen, "")
        self.assertEqual(posts, rf.offered(rd, TORMACH, True)[0])
        self.assertIn("names no shipped post", why)

    def test_other_and_no_choice_offer_every_post(self):
        rd = data()
        for label, word in ((rf.OTHER, "not on the list"), ("", "Choose your machine")):
            posts, chosen, why = rf.offered(rd, label, False)
            self.assertEqual((posts, chosen), (rd["names"], ""))
            self.assertIn(word, why)

    def test_a_wire_edm_machine_gets_no_post_of_a_known_other_kind(self):
        rd = data()
        wire = next(label for label, kinds in rd["kinds"].items() if kinds == ["wire EDM"])
        posts, _, _ = rf.offered(rd, wire, True)
        for mill_or_other in ("Tormach PathPilot", "Grbl 1.1", "Fanuc Lathe", "Sinker EDM (ISO)"):
            self.assertNotIn(mill_or_other, posts)
        self.assertIn("Generic ISO Wire EDM", posts)
        # a post that no machine file uses and whose name says no kind is not guessed: it fits any
        self.assertEqual(rd["postkinds"]["Fanuc"], [])
        self.assertIn("Fanuc", posts)

    def test_post_kinds_come_from_machines_and_names(self):
        kinds = data()["postkinds"]
        self.assertEqual(kinds["Fanuc Lathe"], ["lathe"])
        self.assertEqual(kinds["Grbl 1.1 Laser"], ["laser"])
        self.assertIn("mill", kinds["Tormach PathPilot"])

    def test_no_post_of_a_known_other_kind_is_offered_under_show_all(self):
        # CamCraftLabs#995 item 4, over every machine and every post of the data, not only the
        # few names of the other tests: a post whose kind is known is offered to no machine of
        # another kind. The machine's own post and a post of no known kind fit any machine.
        rd = data()
        kinds = rd["postkinds"]
        machine_posts = dict(rd["machines"])
        for label, machine_kinds in rd["kinds"].items():
            if not machine_kinds:
                continue  # a machine of no known kind is offered every post
            posts, _chosen, _why = rf.offered(rd, label, True)
            own = machine_posts.get(label, "")
            for name in posts:
                if name == own or not kinds.get(name):
                    continue
                self.assertTrue(any(k in machine_kinds for k in kinds[name]),
                                f"{name} of kind {kinds[name]} is offered to {label} of kind {machine_kinds}")

    def test_a_mill_post_names_its_kind_and_a_wire_machine_gets_no_mill_post(self):
        # CamCraftLabs#995 item 4 on the post of the refresh that no machine file names:
        # "Centroid CNC12 Mill" takes its kind from its name, so a wire EDM machine gets none.
        rd = data()
        self.assertEqual(rd["postkinds"]["Centroid CNC12 Mill"], ["mill"])
        wire = next(label for label, kinds in rd["kinds"].items() if kinds == ["wire EDM"])
        posts, _, _ = rf.offered(rd, wire, True)
        self.assertNotIn("Centroid CNC12 Mill", posts)
        mill = next(label for label, kinds in rd["kinds"].items() if kinds == ["mill"])
        posts, _, _ = rf.offered(rd, mill, True)
        self.assertIn("Centroid CNC12 Mill", posts)

    def test_the_page_lists_machines_first_and_the_dates_of_the_lists(self):
        html = rf.report_section(data())
        self.assertLess(html.index('id="rp-machine"'), html.index('id="rp-post"'))
        self.assertIn('<option value="">Choose your machine</option>', html)
        self.assertIn('id="rp-all"', html)
        # The page shows the date of each list next to its commit (CamCraftLabs#995); the date is
        # the one the lists carry, so the test follows the data files instead of a fixed day.
        with open(DATA / "posts.toml", "rb") as f:
            day = tomllib.load(f)["camcraft_date"]
        self.assertRegex(day, r"^\d{4}-\d{2}-\d{2}$")
        self.assertIn(f"of {day}", html)


PAGE = """
class Sel{constructor(v){this._o=v.map(x=>({value:x}));this.value='';}
get options(){return this._o;}set innerHTML(x){this._o=[];}appendChild(o){this._o.push(o);}}
var els={rp:{},'rp-out':{set innerHTML(x){},appendChild(o){if(o.href)out.href=o.href;}},
'rp-machine':new Sel(['',...R.machines.map(m=>m[0]),R.other]),'rp-post':new Sel(['',...R.names]),
'rp-all':{checked:false},'rp-why':{},'rp-go':{},'rp-notes':{value:''}};
for(var i=0;i<4;i++)els['rp-'+i]={value:''};
var out={};globalThis.document={getElementById:id=>els[id],createElement:()=>({})};
globalThis.window={location:{search:SEARCH}};
"""


@unittest.skipUnless(NODE, "node is not installed")
class PageScriptTests(unittest.TestCase):
    def run_js(self, body, search=""):
        rd = data()
        js = (rf.report_script(rd).replace("var RPD=", "var R=RPD=", 1)
              .replace(";\nfunction rpOffered", ";" + PAGE.replace("SEARCH", json.dumps(search)) + "\nfunction rpOffered", 1)
              + body)
        with tempfile.TemporaryDirectory() as t:
            f = Path(t) / "page.js"
            f.write_text("var RPD,R;" + js, encoding="utf-8")
            r = subprocess.run([NODE, str(f)], capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        return json.loads(r.stdout)

    STATE = ("console.log(JSON.stringify({m:els['rp-machine'].value,p:els['rp-post'].value,"
             "all:els['rp-all'].checked,list:els['rp-post'].options.map(o=>o.value)}));")

    def test_the_script_offers_what_the_python_rule_offers(self):
        rd = data()
        cases = [[label, a] for label in [""] + [m[0] for m in rd["machines"]] + [rf.OTHER] for a in (False, True)]
        got = self.run_js(f"console.log(JSON.stringify({json.dumps(cases)}.map(c=>rpOffered(RPD,c[0],c[1]))));")
        self.assertEqual(got, [list(rf.offered(rd, label, a)) for label, a in cases])

    def test_nothing_is_chosen_at_the_start(self):
        s = self.run_js(self.STATE)
        self.assertEqual((s["m"], s["p"], s["all"]), ("", "", False))

    def test_a_link_with_a_machine_chooses_its_post(self):
        for q in ("?machine=Tormach%20%7C%20Tormach%20770MX", "?machine=Tormach%20770MX"):
            s = self.run_js(self.STATE, q)
            self.assertEqual((s["m"], s["p"], s["list"]), (TORMACH, "Tormach PathPilot", ["Tormach PathPilot"]))

    def test_an_old_link_with_a_post_still_chooses_it(self):
        s = self.run_js(self.STATE, "?post=Fanuc")
        self.assertEqual((s["m"], s["p"]), ("", "Fanuc"))
        s = self.run_js(self.STATE, "?machine=Tormach%20770MX&post=Fanuc")
        self.assertEqual((s["m"], s["p"], s["all"]), (TORMACH, "Fanuc", True))

    def test_hiding_other_posts_again_chooses_the_machine_post(self):
        go = (f"els['rp-machine'].value={json.dumps(TORMACH)};els['rp-machine'].onchange();"
              "els['rp-all'].checked=true;els['rp-all'].onchange();els['rp-post'].value='Fanuc';"
              "els['rp-all'].checked=false;els['rp-all'].onchange();"
              "['1.25','0.75','0.375','0.1'].forEach((v,i)=>els['rp-'+i].value=v);els['rp-go'].onclick();"
              "console.log(JSON.stringify({p:els['rp-post'].value,"
              "list:els['rp-post'].options.map(o=>o.value),href:out.href||''}));")
        s = self.run_js(go)
        self.assertEqual((s["p"], s["list"]), ("Tormach PathPilot", ["Tormach PathPilot"]))
        self.assertIn("post=Tormach%20PathPilot&", s["href"])

    def test_other_builds_a_link_that_names_other(self):
        go = ("els['rp-machine'].value=R.other;els['rp-machine'].onchange();els['rp-post'].value='Fanuc';"
              "['1.25','0.75','0.375','0.1'].forEach((v,i)=>els['rp-'+i].value=v);els['rp-go'].onclick();"
              "console.log(JSON.stringify(out.href));")
        href = self.run_js(go)
        self.assertIn("post=Fanuc&vendor=Other%20(type%20it)&model=Other%20(type%20it)&feature=", href)
        self.assertNotIn("machine_type=", href)


class FormLinkTests(unittest.TestCase):
    def test_an_issue_form_link_with_a_post_and_a_machine_names_options_of_the_form(self):
        rd = data()
        form = (ROOT / ".github" / "ISSUE_TEMPLATE" / "support-report.yml").read_text(encoding="utf-8")
        for field in ("post", "vendor", "model"):
            self.assertIn(f"    id: {field}\n", form)
        for name in rd["names"]:
            self.assertIn(f"        - {json.dumps(name)}\n", form)
        self.assertIn(f"        - {json.dumps(TORMACH)}\n", form)


class RefreshTests(unittest.TestCase):
    def test_refresh_writes_both_lists_from_one_commit_with_its_date(self):
        def git(*a):
            subprocess.run(["git", "-C", str(repo), *a], check=True, capture_output=True,
                           env={"GIT_AUTHOR_DATE": "2026-12-21T10:00:00Z", "GIT_COMMITTER_DATE": "2026-12-21T10:00:00Z",
                                "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
                                "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid", "HOME": t})
        with tempfile.TemporaryDirectory() as t:
            repo, out = Path(t) / "cc", Path(t) / "data"
            shutil.copytree(DATA, out)
            # The committed rows carry the older_post mark since CamCraftLabs#995; the throwaway
            # copy takes it off, so the refresh has an unmarked changed post file to report.
            support = out / "support.toml"
            support.write_text(support.read_text(encoding="utf-8").replace("older_post = true\n", ""),
                               encoding="utf-8")
            for rel, text in {
                "crates/app/src/posting_files.rs": 'pub const BUILTINS: &[(&str, AssetFile)] = &[\n    ("Tormach PathPilot", AssetFile("tormach.cps")),\n];\n',
                "assets/posts/tormach.cps": "// a post\n",
                "assets/machines/tormach-770mx.mch": json.dumps({"general": {"kind": "mill", "vendor": "Tormach", "model": "Tormach 770MX"},
                                                                  "controller": {"post": "Tormach PathPilot"}}),
            }.items():
                (repo / rel).parent.mkdir(parents=True, exist_ok=True)
                (repo / rel).write_text(text, encoding="utf-8")
            git("init", "-q")
            git("add", "-A")
            git("commit", "-q", "-m", "x")
            problems = refresh.refresh(str(repo), "HEAD", out, write_forms=False)
            with open(out / "posts.toml", "rb") as f:
                posts = tomllib.load(f)
            with open(out / "machines.toml", "rb") as f:
                machines = tomllib.load(f)
        self.assertEqual(posts["camcraft_date"], "2026-12-21")
        self.assertEqual(machines["camcraft_commit"], posts["camcraft_commit"])
        self.assertEqual([p["name"] for p in posts["post"]], ["Tormach PathPilot"])
        # the changed post file of the three reports needs a person: it is reported, not answered
        self.assertTrue(any("older_post" in str(p) for p in problems), problems)


if __name__ == "__main__":
    unittest.main()
