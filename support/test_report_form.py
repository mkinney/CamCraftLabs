"""The machine-first report form of the support page (CamCraftLabs#995): the machine comes
first and picks its post, the posts of another kind are not offered, "Other (type it)" and a
machine with no post offer every post of the machine's kind, the page shows the date of the
lists, and a link that opens the form with a post or a machine chosen still works.

Provenance: our own tests of support/supportlib.py, support/build_page.py and the form script.
Standard library only; the behaviour of the script itself runs in Node when it is installed.

    python3 -I -m unittest discover -s support -p 'test_*.py'
"""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_page
import reportlib
import statuslib as st
import supportlib as sl
from test_intake import FORM, options

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
COMMIT, POSTS = sl.load_posts(DATA / "posts.toml")
_MCOMMIT, MACHINES = st.load_machines(DATA / "machines.toml")
NAMES = [p["name"] for p in POSTS]


def report_data():
    return build_page.report_data(reportlib.load(DATA))


class PostChoices(unittest.TestCase):
    """The filter itself: a post is offered when its kind is not known, or some machine file of
    the machine's type names it (CamCraftLabs#995). The machine files carry the posts."""

    MACHINES = [
        {"vendor": "A", "model": "Mill 1", "type": "mill (VMC)", "post": "Mill Post"},
        {"vendor": "B", "model": "Wire 1", "type": "wire EDM", "post": "Wire Post"},
        {"vendor": "L", "model": "Lathe 1", "type": "lathe", "post": "Lathe Post"},
        {"vendor": "C", "model": "Mystery", "type": "mill (VMC)", "post": ""},
    ]
    POST_NAMES = ["Mill Post", "Wire Post", "Lathe Post", "Mystery Post"]  # no machine names the last

    def test_a_mill_is_not_offered_the_posts_of_another_kind(self):
        got = sl.post_choices(self.MACHINES, self.POST_NAMES, "mill (VMC)")
        self.assertEqual(["Mill Post", "Mystery Post"], got)  # its own post; the post of no known kind

    def test_the_kind_is_known_only_from_the_machine_files(self):
        self.assertEqual(["Mystery Post", "Wire Post"], sl.post_choices(self.MACHINES, self.POST_NAMES, "wire EDM"))
        self.assertEqual(["Lathe Post", "Mystery Post"], sl.post_choices(self.MACHINES, self.POST_NAMES, "lathe"))

    def test_an_unknown_kind_offers_every_post(self):
        self.assertEqual(sorted(self.POST_NAMES, key=str.lower),
                         sl.post_choices(self.MACHINES, self.POST_NAMES, ""))

    def test_the_real_mill_is_not_offered_a_wire_edm_post(self):
        mill = next(m for m in MACHINES if m["model"] == "Tormach 770MX")
        choices = sl.post_choices(MACHINES, NAMES, mill["type"])
        self.assertIn("Tormach PathPilot", choices)  # the post of its machine file
        for other in ("Brother HS Wire EDM", "Grbl 1.1 Laser", "Tormach PathPilot Lathe",
                      "Tormach PathPilot Plasma"):
            self.assertNotIn(other, choices)

    def test_a_real_machine_with_no_post_is_not_offered_a_mill_post(self):
        wire = next(m for m in MACHINES if m["type"] == "wire EDM" and not m["post"])
        choices = sl.post_choices(MACHINES, NAMES, wire["type"])
        self.assertIn("Brother HS Wire EDM", choices)
        self.assertNotIn("Haas", choices)  # only a mill machine file names it


class ReportFormData(unittest.TestCase):
    def test_every_machine_carries_its_post_its_type_and_the_posts_it_may_pick(self):
        rd = report_data()
        entry = next(m for m in rd["machines"] if m[0] == "Tormach | Tormach 770MX")
        self.assertEqual(entry[:3], ["Tormach | Tormach 770MX", "Tormach PathPilot", "mill (VMC)"])
        self.assertIn("Tormach PathPilot", entry[3])
        self.assertNotIn("Brother HS Wire EDM", entry[3])
        without = next(m for m in rd["machines"] if m[1] == "")
        self.assertEqual(without[3], sl.post_choices(MACHINES, NAMES, without[2]))


class FormStructure(unittest.TestCase):
    """The form starts with the machine, chooses nothing, and the page says why (CamCraftLabs#995)."""

    def setUp(self):
        self.html = build_page.build([], POSTS, {}, COMMIT, report=report_data())

    def test_the_machine_comes_first_and_nothing_is_chosen(self):
        self.assertLess(self.html.index('id="rp-machine"'), self.html.index('id="rp-post"'))
        self.assertIn('<option value="">Choose your machine</option>', self.html)
        post_select = self.html.split('id="rp-post">', 1)[1].split("</select>", 1)[0]
        self.assertEqual(post_select, '<option value="">Choose your machine first</option>')

    def test_the_machine_list_offers_other_too(self):
        machine_select = self.html.split('id="rp-machine">', 1)[1].split("</select>", 1)[0]
        self.assertEqual(machine_select.count("<option"), len(MACHINES) + 2)  # placeholder, machines, Other
        self.assertIn(f'<option value="{st.OTHER}">{st.OTHER}</option>', machine_select)

    def test_the_page_carries_the_why(self):
        self.assertIn('<small id="rp-why"></small>', self.html)

    def test_the_script_fills_the_posts_from_the_machine_and_the_data(self):
        js = build_page.report_script(report_data())
        self.assertIn(f"var OTHER={st.OTHER!r}".replace("'", '"'), js)
        self.assertIn("document.getElementById('rp-machine').onchange=machineChanged;", js)
        self.assertIn("document.getElementById('rp-post').onchange=postChanged;", js)
        self.assertIn("fillPost(m[3]", js)  # Show all posts, and a machine with no post: the data's list
        self.assertIn("allPosts()", js)  # "Other (type it)": every post
        for why in ("names this post", "names no post", "not on the list", "on purpose"):
            self.assertIn(why, js)


class ListsDate(unittest.TestCase):
    def test_the_page_shows_the_date_of_its_lists_next_to_the_commit(self):
        date = sl.camcraft_date(DATA / "posts.toml")
        self.assertRegex(date, r"^\d{4}-\d{2}-\d{2}$")
        self.assertRegex(sl.camcraft_date(DATA / "machines.toml"), r"^\d{4}-\d{2}-\d{2}$")
        html = build_page.build([], POSTS, {}, COMMIT, date=date)
        self.assertIn(f"at commit <code>{COMMIT[:12]}</code> ({date})", html)

    def test_without_a_date_the_page_shows_only_the_commit(self):
        html = build_page.build([], POSTS, {}, COMMIT)
        self.assertIn(f"at commit <code>{COMMIT[:12]}</code>.", html)


class OldLinkTests(unittest.TestCase):
    """A link that opens the form with a post or a machine chosen still works: the names an old
    link carries are still options of the regenerated form, and the link keeps its shape."""

    REAL = [1.251, 0.757, 0.371, 0.099]  # the owner's 770MX run (CamCraftLabs#107)

    def test_an_old_filled_link_still_names_listed_choices(self):
        loaded = reportlib.load(DATA)
        machine = reportlib.find_machine(loaded, "Tormach 770MX")
        post = loaded["posts"]["Tormach PathPilot"]
        graded = reportlib.grade_all(loaded, self.REAL)
        params = dict(reportlib.link_params(loaded, "Tormach PathPilot", post, machine, "handle", graded, ""))
        for field in ("post", "vendor", "model", "control"):
            self.assertIn(params[field], options(FORM, field))

    def test_the_page_still_builds_that_link(self):
        js = build_page.REPORT_JS
        self.assertIn("issues/new?template=support-report.yml", js)
        for frag in ("['post',post]", "['vendor',", "['model',", "['post_hash',RPD.posts[post]||'']"):
            self.assertIn(frag, js)


class NodeBehaviour(unittest.TestCase):
    """The form's behaviour itself, in Node with the small DOM stub of report_form_test.mjs."""

    def test_the_form_behaves(self):
        node = shutil.which("node")
        if not node:
            self.skipTest("node is not installed")
        rd = report_data()
        with tempfile.TemporaryDirectory() as t:
            script = Path(t) / "rp.js"
            script.write_text(build_page.report_script(rd), encoding="utf-8")
            r = subprocess.run([node, str(ROOT / "support" / "report_form_test.mjs"), str(script)],
                               capture_output=True, text=True, check=False)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn("behave", r.stdout)


if __name__ == "__main__":
    unittest.main()
