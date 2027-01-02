"""Tests of the host-name rule of the output check (CamCraftLabs#88) and the support page in the site.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

A known CamCraft post or machine file name (exactly as listed in data/support/) and JavaScript member
access in a .js/.css file (d.type) are not host names. Any other .cps/.mch name and a real host
(example.org, nas.home.arpa, user@host:path, a URL) are caught in prose, in an inline <script>/<style>
of a page (checked as strictly as prose, as on main) and in a .js file. No network.
"""

import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check_site as cs  # noqa: E402
import sitelib as sl  # noqa: E402
from test_site import write_site  # noqa: E402

ROOT = HERE.parent.parent


class HostRuleTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.out = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        write_site(self.out)

    def page(self, body: str) -> list[str]:
        (self.out / "status" / "index.html").write_text(sl.page("status", body, "abc1234"))
        return cs.check(self.out)

    def test_known_post_and_machine_files_are_not_hosts(self):
        body = "<p><b>Tormach</b><br><small>tormach.cps</small> ac-trunnion-mach4.mch haas.cps</p>"
        self.assertEqual(self.page(body), [])

    def test_unknown_cps_or_mch_name_is_still_a_host(self):
        # The exemption is the exact file names of data/support/, not the .cps/.mch suffix.
        for bad in ("<p>x.cps</p>", "<p>buildbox.cps</p>", "<p>nas.home.mch</p>"):
            with self.subTest(bad=bad):
                self.assertTrue(self.page(bad), f"not caught: {bad}")

    def test_member_access_in_a_js_or_css_file_is_not_a_host(self):
        (self.out / "status" / "filter.js").write_text("var t=d.type;r.hidden=x.checked;d.dataset.tiers.split(' ');")
        (self.out / "status" / "style.css").write_text(".t-Gold{background:#fff}a.st{color:red}")
        self.assertEqual(cs.check(self.out), [])

    def test_real_hosts_are_still_caught_in_prose(self):
        for bad in ("<p>see example.org</p>", "<p>upload to buildbox.example.net</p>",
                    "<p>rsync deploy@web01:/var/www</p>", "<p>user@host:path</p>",
                    "<p>https://example.org/x</p>", "<p>build.local is down</p>"):
            with self.subTest(bad=bad):
                self.assertTrue(self.page(bad), f"not caught: {bad}")

    def test_real_hosts_are_still_caught_in_an_inline_script(self):
        for bad in ("<script>var h='example.org';</script>", "<script>var t='user@host:path';</script>",
                    "<script>var u='https://example.com/a';</script>", "<style>/* buildbox.lan */</style>"):
            with self.subTest(bad=bad):
                self.assertTrue(self.page(bad), f"not caught: {bad}")

    def test_any_host_in_inline_script_or_style_of_the_index_fails(self):
        # The seeded faults of the PR #111 review: they passed while inline code got the code rule.
        for bad in ("<script>var h='nas.home.arpa';</script>", "<style>/* pi.home */</style>",
                    "<script>var h='mail.example.ch';</script>",
                    '<script type="application/json">{"h":"nas.home.arpa"}</script>',
                    "<script>var h='box.homelab';</script>", "<style>/* x.cps */</style>"):
            with self.subTest(bad=bad):
                index = self.out / "index.html"
                orig = index.read_text(encoding="utf-8")
                index.write_text(orig.replace("</body>", bad + "</body>"), encoding="utf-8")
                try:
                    errs = cs.check(self.out)
                finally:
                    index.write_text(orig, encoding="utf-8")
                self.assertTrue(any(e.startswith("index.html: host name") for e in errs), f"not caught: {bad}")

    def test_real_hosts_are_still_caught_in_a_js_file(self):
        for bad in ("var h='example.org';", "x('user@host:path')", "fetch('//cdn.example.net/x')",
                    "var m='someone@example.com';", "var h='nas.home.arpa';", "/* pi.home */",
                    "var h='mail.example.ch';"):
            with self.subTest(bad=bad):
                (self.out / "status" / "app.js").write_text(bad)
                self.assertTrue(cs.check(self.out), f"not caught: {bad}")

    def test_only_link_js_may_name_the_two_public_sites_it_reads(self):
        # CamCraftLabs#429: the real link.js passes; the same hosts in another script, and another host
        # in link.js, do not.
        real = (ROOT / "crates" / "machinability-web" / "web" / "link.js").read_text(encoding="utf-8")
        (self.out / "status" / "link.js").write_text(real, encoding="utf-8")
        self.assertEqual(cs.check(self.out), [])
        for name, bad in (("app.js", "var u='https://workshop.solidcraft.io/api/index.json';"),
                          ("app.js", "var h='raw.githubusercontent.com';"),
                          ("link.js", "var u='https://example.org/x';"), ("link.js", "var h='example.org';")):
            with self.subTest(name=name, bad=bad):
                f = self.out / "status" / name
                f.write_text(bad)
                self.assertTrue(cs.check(self.out), f"not caught: {bad}")
                f.unlink()

    def test_unknown_extension_in_prose_is_still_a_host(self):
        # The file-extension list is what keeps a name out; a name ending in anything else is flagged.
        self.assertTrue(any("host name 'part.weird'" in e for e in self.page("<p>part.weird</p>")))


class SupportPageInSiteTests(unittest.TestCase):
    """The real support page, in its site form, passes the output check (no false host names)."""

    def test_support_page_passes_the_check(self):
        with tempfile.TemporaryDirectory() as t:
            out = Path(t)
            write_site(out, extra_index='<a href="support/">support</a>')
            r = subprocess.run(
                [sys.executable, "-I", str(ROOT / "support" / "build_page.py"), "--site", str(out / "support"),
                 "--commit", "abc1234"], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(cs.check(out), [])
            html = (out / "support" / "index.html").read_text(encoding="utf-8")
            self.assertIn(sl.build_line("abc1234"), html)
            self.assertNotIn("labs-banner", html)  # its own notice says what is true
            self.assertIn("not a safety certificate", html)

    def test_registry_lists_the_support_page_in_folder_support(self):
        reg = tomllib.loads((HERE / "tools.toml").read_text(encoding="utf-8"))
        web = {t["row"]: t["id"] for t in reg["tool"] if t.get("web")}
        self.assertEqual(web.get("support-tiers"), "support")
        self.assertIn('build_page.py --site "$out/support"', (HERE / "build.sh").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
