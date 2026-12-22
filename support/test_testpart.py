"""Tests of the LABS-TP1 support test part and its generator (CamCraftLabs#105). Run:

    python3 -I -m unittest discover -s support -p 'test_*.py'

The generator is tested end to end with a stub camcraft-cli and a throwaway data
directory and git repository (no CamCraft build, no network); the committed reference
run is checked against the part definition and the post pins it claims to come from.
"""

import hashlib
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parent / "testpart"))
import make
import profile as tp_profile

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "support"
REFERENCE = ROOT / "support" / "testpart" / "reference"
PART = tp_profile.load_part(ROOT / "support" / "testpart" / "part.toml")


def dxf_entities(text):
    """The (entity, pairs) of a minimal DXF: group code and value strictly alternate."""
    lines = text.splitlines()
    pairs = [(int(lines[i]), lines[i + 1]) for i in range(0, len(lines) - 1, 2)]
    out, cur = [], {}
    for code, value in pairs:
        if code == 0:
            if cur:
                entity = dict(cur)
                out.append((entity.pop(0), entity))
            cur = {}
        cur[code] = value
    return out


class PartDefinitionTests(unittest.TestCase):
    def test_the_two_unit_readings_of_every_number_agree(self):
        tp_profile.check_units(PART)  # raises PartError on any mismatch

    def test_a_bad_definition_is_refused(self):
        base = (ROOT / "support" / "testpart" / "part.toml").read_text()
        bad = tomllib.loads(base.replace("diameter_mm = 9.525", "diameter_mm = 10.0"))
        with self.assertRaises(tp_profile.PartError):
            tp_profile.check_units(bad)  # 10 mm != 0.375 in x 25.4
        bad = tomllib.loads(base.replace("helix_pitch_mm = 1.27", "helix_pitch_mm = 6.0"))
        with self.assertRaises(tp_profile.PartError):
            tp_profile.check_units(bad)  # a helix over the 15 degrees CamCraft allows

    def test_the_profile_dxf_is_the_rounded_rectangle_of_the_definition(self):
        text = tp_profile.dxf_profile(PART)
        self.assertTrue(text.endswith("0\nEOF\n"))
        ents = dxf_entities(text)
        lines = [p for (e, p) in ents if e == "LINE"]
        arcs = [p for (e, p) in ents if e == "ARC"]
        self.assertEqual((len(lines), len(arcs)), (4, 4))
        prof = PART["profile"]
        w, h, r = prof["length_mm"], prof["width_mm"], prof["corner_radius_mm"]
        xs = [float(p[10]) for p in lines] + [float(p[11]) for p in lines]
        ys = [float(p[20]) for p in lines] + [float(p[21]) for p in lines]
        self.assertAlmostEqual(max(xs) - min(xs), w)
        self.assertAlmostEqual(max(ys) - min(ys), h)
        self.assertAlmostEqual(min(xs), -w / 2)  # centred on the origin
        self.assertAlmostEqual(min(ys), -h / 2)
        self.assertTrue(all(abs(float(p[40]) - r) < 1e-9 for p in arcs))

    def test_the_material_names_the_report_uses(self):
        with open(DATA / "testpart.toml", "rb") as f:
            tp = tomllib.load(f)
        self.assertEqual(tp["part"], PART["part"]["name"])
        self.assertEqual(tp["material"], PART["part"]["material"])
        self.assertEqual(tp["feature"], PART["part"]["feature"])


class CamscriptTests(unittest.TestCase):
    def script(self, units):
        return make.camscript(PART, "Tormach PathPilot", "/x/tormach.cps", units, "tormach-pathpilot")

    def test_the_inch_program_asks_for_inches_and_the_metric_one_does_not(self):
        self.assertIn('cam.call("set_units", { unit: "inch" });', self.script("inch"))
        self.assertNotIn("set_units", self.script("mm"))

    def test_the_script_carries_the_definition_of_the_part(self):
        s = self.script("inch")
        for want in ('cam.call("set_tool_number", { number: 31, tool: "TP-14-3FL" });',
                     "feed: 863.6", "plunge_feed: 431.8",  # F34 and its half, in mm/min
                     "kind: \"end_mill\", diameter: 6.35", "flutes: 3", "rpm: 9500",
                     "radius: 4.7625",  # the 0.375 in bore
                     "stepdown: 1.27",  # the helix pitch
                     'cam.importDxf("profile.dxf", { units: "mm", name: "profile" });',
                     'stock_point: { x: "min", y: "min", z: "max" }',
                     "cam.verify()",
                     'cam.post({ to: "tormach-pathpilot.nc", cps: "/x/tormach.cps" });'):
            self.assertIn(want, s)

    def test_units_follow_the_posts_own_program_units(self):
        self.assertEqual(make.units_for(["mm", "inch"]), "inch")
        self.assertEqual(make.units_for(["mm"]), "mm")
        self.assertEqual(make.units_for(["inch"]), "inch")

    def test_read_cps_units(self):
        self.assertEqual(make.read_cps_units('programUnits = "mm inch";'), ["mm", "inch"])
        self.assertEqual(make.read_cps_units('x\nprogramUnits = "mm";\ny'), ["mm"])
        with self.assertRaises(make.MakeError):
            make.read_cps_units("no units here")

    def test_the_sha_check_refuses_a_post_that_moved(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            posts_dir = t / "assets" / "posts"
            posts_dir.mkdir(parents=True)
            (posts_dir / "fake.cps").write_text('programUnits = "mm inch";')
            good = hashlib.sha256((posts_dir / "fake.cps").read_bytes()).hexdigest()
            env = {"PATH": "/usr/bin:/bin:/usr/local/bin", "HOME": str(t),
                   "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t",
                   "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
            subprocess.run(["git", "init", "-q", str(t)], check=True, env=env)
            subprocess.run(["git", "-C", str(t), "add", "."], check=True, env=env)
            subprocess.run(["git", "-C", str(t), "commit", "-qm", "stub"], check=True, env=env)
            posts = [{"name": "Fake", "file": "fake.cps", "sha256": good}]
            work = t / "work"
            work.mkdir()
            got = make.extract_posts(t, "HEAD", posts, work)
            self.assertEqual(got["Fake"][1], ["mm", "inch"])
            posts[0]["sha256"] = "0" * 64
            with self.assertRaises(make.MakeError):
                make.extract_posts(t, "HEAD", posts, work)


class StubRunTests(unittest.TestCase):
    """The generator end to end with a stub camcraft-cli, a throwaway data dir and git repo."""

    STUB = """#!{python}
import re, sys
text = open(sys.argv[-1]).read()
if "refus" in sys.argv[-1].lower():
    sys.stderr.write("camcraft-cli: post blocked - the setup is refused by the stub\\n")
    sys.exit(1)
m = re.search(r'cam.post\\(\\{{ to: "([^"]+)"', text)
open(m.group(1), "w").write("(stub program)\\nM30\\n")
"""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.t = Path(self.tmp.name)
        self.git = self.t / "git"
        self.git.mkdir()
        posts_dir = self.git / "assets" / "posts"
        posts_dir.mkdir(parents=True)
        self.posts = []
        for name, fname, units in (("Fake Inch", "fake-inch.cps", "mm inch"),
                                   ("Fake Metric", "fake-metric.cps", "mm"),
                                   ("Fake Refused", "fake-refused.cps", "mm inch")):
            (posts_dir / fname).write_text(f'programUnits = "{units}";\n')
            digest = hashlib.sha256((posts_dir / fname).read_bytes()).hexdigest()
            self.posts.append({"name": name, "file": fname, "sha256": digest})
        env = {"PATH": "/usr/bin:/bin:/usr/local/bin", "HOME": str(self.t)}
        subprocess.run(["git", "init", "-q", str(self.git)], check=True, env=env)
        subprocess.run(["git", "-C", str(self.git), "add", "."], check=True, env=env)
        commit_env = dict(env, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t",
                          GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t")
        subprocess.run(["git", "-C", str(self.git), "commit", "-qm", "stub"], check=True, env=commit_env)
        self.commit = subprocess.run(["git", "-C", str(self.git), "rev-parse", "HEAD"],
                                     capture_output=True, text=True, check=True).stdout.strip()
        data = self.t / "data"
        data.mkdir()
        (data / "testpart.toml").write_text((DATA / "testpart.toml").read_text())
        (data / "posts.toml").write_text(
            f'camcraft_commit = "{self.commit}"\n'
            + "".join(f'\n[[post]]\nname = "{p["name"]}"\nfile = "{p["file"]}"\nsha256 = "{p["sha256"]}"\n'
                      for p in self.posts))
        stub = self.t / "stub-cli"
        stub.write_text(self.STUB.format(python=sys.executable))
        stub.chmod(0o755)
        self.stub = str(stub)

    def tearDown(self):
        self.tmp.cleanup()

    def run_make(self, out, *extra):
        return subprocess.run(
            [sys.executable, "-I", str(ROOT / "support" / "testpart" / "make.py"), self.stub,
             "--out", str(out), "--camcraft", str(self.git), "--commit", self.commit,
             "--data", str(self.t / "data"), *extra],
            capture_output=True, text=True)

    def test_one_command_makes_a_program_per_post_and_a_refusal_is_a_result(self):
        out = self.t / "out"
        r = self.run_make(out)
        self.assertEqual(r.returncode, 0, r.stderr)
        with open(out / "manifest.toml", "rb") as f:
            manifest = tomllib.load(f)
        self.assertEqual(manifest["part"], "LABS-TP1")
        self.assertEqual(manifest["camcraft_commit"], self.commit)
        by = {p["name"]: p for p in manifest["post"]}
        self.assertEqual(by["Fake Inch"]["units"], "inch")
        self.assertEqual(by["Fake Inch"]["status"], "posted")
        self.assertEqual(by["Fake Metric"]["units"], "mm")
        self.assertEqual(by["Fake Metric"]["status"], "posted")
        self.assertEqual(by["Fake Refused"]["status"], "refused")
        self.assertIn("post blocked", by["Fake Refused"]["refused"])
        self.assertTrue((out / "fake-inch" / "fake-inch.nc").exists())
        self.assertTrue((out / "fake-metric" / "fake-metric.camscript").exists())
        self.assertTrue((out / "fake-metric" / "profile.dxf").exists())
        sheet = (out / "SETUP.md").read_text()
        self.assertIn("Fake Inch", sheet)
        self.assertIn("refused: post blocked", sheet)
        self.assertIn("/report", sheet)

    def test_the_stub_programs_carry_the_unit_the_post_states(self):
        out = self.t / "out"
        self.run_make(out)
        inch = (out / "fake-inch" / "fake-inch.camscript").read_text()
        metric = (out / "fake-metric" / "fake-metric.camscript").read_text()
        self.assertIn('set_units", { unit: "inch" }', inch)
        self.assertNotIn("set_units", metric)

    def test_a_post_filter_runs_only_what_is_asked(self):
        out = self.t / "out"
        r = self.run_make(out, "--posts", "Fake Metric")
        self.assertEqual(r.returncode, 0, r.stderr)
        with open(out / "manifest.toml", "rb") as f:
            manifest = tomllib.load(f)
        self.assertEqual([p["name"] for p in manifest["post"]], ["Fake Metric"])

    def test_an_unknown_post_or_a_missing_cli_is_refused(self):
        r = self.run_make(self.t / "out", "--posts", "Nope")
        self.assertEqual(r.returncode, 1)
        self.assertIn("is a shipped post", r.stderr)
        r = subprocess.run([sys.executable, "-I", str(ROOT / "support" / "testpart" / "make.py"),
                            str(self.t / "no-such-cli"), "--data", str(self.t / "data")],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 1)
        self.assertIn("no camcraft-cli", r.stderr)


def ref_program(row):
    """The committed program of one manifest row: reference/<post slug>/<program>."""
    return REFERENCE / make.slug(row["name"]) / row["program"]


class ReferenceRunTests(unittest.TestCase):
    """The committed reference run of every shipped post (CamCraftLabs#105, the 770MX program)."""

    def manifest(self):
        with open(REFERENCE / "manifest.toml", "rb") as f:
            return tomllib.load(f)

    def test_the_manifest_covers_every_shipped_post(self):
        with open(DATA / "posts.toml", "rb") as f:
            pins = tomllib.load(f)
        manifest = self.manifest()
        self.assertEqual(manifest["camcraft_commit"], pins["camcraft_commit"])
        by = {p["name"]: p for p in manifest["post"]}
        self.assertEqual(set(by), {p["name"] for p in pins["post"]})
        for pin in pins["post"]:
            row = by[pin["name"]]
            self.assertEqual(row["file"], pin["file"])
            if row["status"] == "posted":
                nc = ref_program(row)
                self.assertEqual(row["program_sha256"], hashlib.sha256(nc.read_bytes()).hexdigest(),
                                 pin["name"])
                self.assertGreater(row["program_lines"], 10, pin["name"])
            else:
                self.assertNotIn("program_sha256", row)
                self.assertTrue(row["refused"])

    def test_the_770mx_program_keeps_the_part_and_the_feeds_of_107(self):
        """The Tormach PathPilot program of the reference run: inch, T31, the feeds of #107.

        The run was made again at the current CamCraft commit (CamCraftLabs#995): the post file
        changed since the owner's cut, so the program is the current post's output. It keeps the
        part and the feeds of the owner's run; the owner's rows keep the hash of the post file
        they were cut with (older_post, CamCraftLabs#995).
        """
        nc = (REFERENCE / "tormach-pathpilot" / "tormach-pathpilot.nc").read_text()
        self.assertIn("G20", nc)                      # inch
        self.assertIn("T31 M6", nc)
        self.assertIn("FLAT END MILL D0.25", nc)
        self.assertIn("S9500 M3", nc)
        self.assertIn("F34", nc)                      # the feed of the first run
        self.assertIn("G54", nc)
        # face 0.010, contour to 0.110 below the stock top, the helical bore at the centre
        self.assertIn("Z-0.01", nc)
        self.assertIn("Z-0.11", nc)
        self.assertIn("G3", nc)
        self.assertTrue(nc.endswith("M30\n"))
        # the committed program is the one the manifest records
        row = next(p for p in self.manifest()["post"] if p["name"] == "Tormach PathPilot")
        self.assertEqual(row["status"], "posted")
        self.assertEqual(row["program_sha256"], hashlib.sha256(nc.encode()).hexdigest())

    def test_every_posted_program_is_the_units_its_post_states(self):
        """Every program states the tool in its own unit: D0.25 for inch, D6.35 for mm.

        A post whose control reads the tool from its own tool table states no diameter; its unit
        word is the check instead (Centroid CNC12 Mill states G20 for its inch program,
        CamCraftLabs#995).
        """
        no_tool_mark = {"Centroid CNC12 Mill": ("G20", "G21")}
        for row in self.manifest()["post"]:
            if row["status"] != "posted":
                continue
            nc = ref_program(row).read_text()
            if row["name"] in no_tool_mark:
                inch_mark, mm_mark = no_tool_mark[row["name"]]
                self.assertIn(inch_mark if row["units"] == "inch" else mm_mark, nc, row["name"])
                continue
            mark = "D0.25" if row["units"] == "inch" else "D6.35"
            self.assertIn(mark, nc, row["name"])


if __name__ == "__main__":
    unittest.main()
