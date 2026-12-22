"""Tests of scripts/site/versions.py (CamCraftLabs#329): content-hash versions on the asset links.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network. The pages are small synthetic copies of the Labs tool pages.
"""

import hashlib
import io
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import versions as vs  # noqa: E402

PAGE = """<!doctype html>
<html><head>
<link rel="stylesheet" href="style.css">
<script src="theme.js"></script>
<link rel="stylesheet" href="../site.css">
</head><body><main>
<a href="examples/">examples</a> <a href="../">all tools</a> <a href="other.html">other</a>
<a href="https://github.com/o/r/blob/main/x.js">source</a> <a href="#top">top</a>
<img src="pic.svg" alt="">
<script type="module" src="app.js"></script>
</main></body></html>
"""
APP = """import { a } from "./a.js";
import { load } from './glue.js';
const reader = await load(await fetch("tool.wasm", { cache: "no-cache" }));
const ex = await (await fetch("example.step")).arrayBuffer();
const missing = fetch("not-built.wasm");
const url = new URL("tool.wasm", import.meta.url);
const s = "from ./a.js is only text";
"""


def h(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()[:12]


class VersionTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.out = Path(self._tmp.name) / "site"
        self.addCleanup(self._tmp.cleanup)
        t = self.out / "tool"
        t.mkdir(parents=True)
        (self.out / "site.css").write_text("body{}")
        (t / "index.html").write_text(PAGE)
        (t / "other.html").write_text("<p>other</p>")
        (t / "style.css").write_text("[data-theme=dark]{color:#eee}")
        (t / "theme.js").write_text("document.documentElement.dataset.theme = 'auto';")
        (t / "app.js").write_text(APP)
        (t / "a.js").write_text('import { b } from "./b.js";\nexport const a = b;\n')
        (t / "b.js").write_text("export const b = 1;\n")
        (t / "glue.js").write_text("export async function load(r) { return r; }\n")
        (t / "tool.wasm").write_bytes(b"\0asm\1\0\0\0")
        (t / "example.step").write_text("ISO-10303-21;")
        (t / "pic.svg").write_text("<svg/>")
        self.t = t

    def apply(self):
        return vs.Versions(self.out).apply()

    def test_every_css_js_and_wasm_link_of_a_page_gets_the_hash_of_its_file(self):
        self.assertEqual(self.apply(), 2)
        page = (self.t / "index.html").read_text()
        self.assertIn(f'href="style.css?v={h((self.t / "style.css").read_bytes())}"', page)
        self.assertIn(f'src="theme.js?v={h((self.t / "theme.js").read_bytes())}"', page)
        self.assertIn(f'href="../site.css?v={h(b"body{}")}"', page)
        self.assertIn(f'src="app.js?v={h((self.t / "app.js").read_bytes())}"', page)
        # Folders, pages, images, external links and fragments stay as they are.
        for same in ('href="examples/"', 'href="../"', 'href="other.html"', 'src="pic.svg"', 'href="#top"',
                     'href="https://github.com/o/r/blob/main/x.js"'):
            self.assertIn(same, page)

    def test_imports_and_fetches_of_a_script_get_the_hash(self):
        self.apply()
        app = (self.t / "app.js").read_text()
        wasm = h(b"\0asm\1\0\0\0")
        self.assertIn(f'from "./a.js?v={h((self.t / "a.js").read_bytes())}"', app)
        self.assertIn(f"from './glue.js?v={h((self.t / 'glue.js').read_bytes())}'", app)
        self.assertIn(f'fetch("tool.wasm?v={wasm}", {{ cache: "no-cache" }})', app)
        self.assertIn(f'fetch("example.step?v={h(b"ISO-10303-21;")}")', app)
        self.assertIn(f'new URL("tool.wasm?v={wasm}", import.meta.url)', app)
        self.assertIn('fetch("not-built.wasm")', app)  # not in the site: left alone
        self.assertIn('"from ./a.js is only text"', app)

    def test_a_change_deep_in_the_imports_changes_the_page(self):
        # b.js is imported by a.js, which app.js imports: a new b.js must give app.js a new address,
        # else the browser keeps the old app.js, a.js and b.js.
        self.apply()
        before = (self.t / "index.html").read_text()
        app_before = (self.t / "app.js").read_text()
        (self.t / "index.html").write_text(PAGE)
        (self.t / "app.js").write_text(APP)
        (self.t / "a.js").write_text('import { b } from "./b.js";\nexport const a = b;\n')
        (self.t / "b.js").write_text("export const b = 2;\n")
        self.apply()
        self.assertNotEqual((self.t / "app.js").read_text(), app_before)
        self.assertNotEqual((self.t / "index.html").read_text(), before)
        # The style sheet did not change: its address stays, so its cache stays good.
        self.assertIn(f'href="style.css?v={h((self.t / "style.css").read_bytes())}"', before)
        self.assertIn(f'href="style.css?v={h((self.t / "style.css").read_bytes())}"', (self.t / "index.html").read_text())

    def test_the_same_build_gives_the_same_addresses_and_a_second_run_changes_nothing(self):
        self.apply()
        files = {p: p.read_bytes() for p in self.out.rglob("*") if p.is_file()}
        self.apply()
        self.assertEqual({p: p.read_bytes() for p in self.out.rglob("*") if p.is_file()}, files)

    def test_check_finds_a_missing_or_stale_version(self):
        self.assertTrue(any("style.css: no version" in b for b in vs.Versions(self.out).problems()))
        self.apply()
        self.assertEqual(vs.Versions(self.out).problems(), [])
        # A file changed after the versions were made (e.g. a banner appended): the check fails.
        with open(self.t / "style.css", "a") as f:
            f.write(".labs-banner{}")
        bad = vs.Versions(self.out).problems()
        self.assertEqual(len(bad), 1, bad)
        self.assertIn("tool/index.html: style.css: ?v=", bad[0])

    def test_an_import_cycle_is_an_error(self):
        (self.t / "b.js").write_text('import { a } from "./a.js";\nexport const b = 1;\n')
        with self.assertRaises(vs.VersionError) as e:
            self.apply()
        self.assertIn("import cycle", str(e.exception))
        self.assertIn("a.js -> tool/b.js -> tool/a.js", str(e.exception))

    def test_a_link_outside_the_site_is_left_alone(self):
        (self.out.parent / "outside.css").write_text("x")
        (self.t / "index.html").write_text('<link rel="stylesheet" href="../../outside.css">')
        self.apply()
        self.assertIn('href="../../outside.css"', (self.t / "index.html").read_text())

    def test_command_line(self):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            self.assertEqual(vs.main(["--check", str(self.out)]), 1)
            self.assertEqual(vs.main([str(self.out)]), 0)
            self.assertEqual(vs.main(["--check", str(self.out)]), 0)
            self.assertEqual(vs.main([]), 2)
            self.assertEqual(vs.main([str(self.out / "nope")]), 2)
        self.assertIn("no version", err.getvalue())

    def test_an_inline_module_script_gets_versions_and_is_checked(self):
        page = PAGE.replace(
            "</main>",
            '<script type="module">import { a } from "./a.js"; const d = fetch("example.step");</script>\n'
            '<script type="application/json">{"from": "./a.js"}</script>\n</main>',
        )
        (self.t / "index.html").write_text(page)
        bad = vs.Versions(self.out).problems()
        self.assertTrue(any("tool/index.html: ./a.js: no version" in b for b in bad), bad)
        self.assertTrue(any("tool/index.html: example.step: no version" in b for b in bad), bad)
        self.apply()
        got = (self.t / "index.html").read_text()
        self.assertIn(f'import {{ a }} from "./a.js?v={h((self.t / "a.js").read_bytes())}"', got)
        self.assertIn(f'fetch("example.step?v={h(b"ISO-10303-21;")}")', got)
        self.assertIn('{"from": "./a.js"}', got)  # data, not code: left alone
        self.assertEqual(vs.Versions(self.out).problems(), [])
        # A page whose inline import names an old version fails the check.
        (self.t / "a.js").write_text("export const a = 3;\n")
        (self.t / "index.html").write_text(got)
        self.assertTrue(any("./a.js: ?v=" in b for b in vs.Versions(self.out).problems()))

    def test_a_fetch_in_a_script_run_by_a_page_of_another_folder_is_refused(self):
        # A browser resolves fetch("x") from the page, not from the script: lib/load.js run by
        # tool/index.html would fetch tool/data.json, and the hash of lib/data.json would be wrong.
        lib = self.out / "lib"
        lib.mkdir()
        (lib / "data.json").write_text("{}")
        (lib / "load.js").write_text('export const d = fetch("data.json");\nexport const u = new URL("data.json", import.meta.url);\n')
        (self.t / "b.js").write_text('import { d } from "../lib/load.js";\nexport const b = 1;\n')
        bad = vs.Versions(self.out).problems()
        self.assertTrue(any('lib/load.js: fetch("data.json") resolves from the page in tool/' in b for b in bad), bad)
        with self.assertRaises(vs.VersionError) as e:
            self.apply()
        self.assertIn('write new URL("data.json", import.meta.url)', str(e.exception))
        # With only new URL(..., import.meta.url), which resolves from the script, it is fine.
        (lib / "load.js").write_text('export const u = new URL("data.json", import.meta.url);\n')
        self.apply()
        self.assertEqual(vs.Versions(self.out).problems(), [])
        self.assertIn(f'new URL("data.json?v={h(b"{}")}", import.meta.url)', (lib / "load.js").read_text())

    def test_the_shared_design_reader_gets_versions_down_to_its_parts(self):
        # CamCraftLabs#430: a page of another folder imports the one reader; a new part of the engine
        # must change every address up to the page, and the worker's.
        d = self.out / "machinability" / "design-reader"
        d.mkdir(parents=True)

        def run(part: bytes) -> tuple[str, str]:
            (d / "engine.0.bin").write_bytes(part)
            (d / "parts.js").write_text('export const PARTS = [\n  new URL("./engine.0.bin", import.meta.url),\n];\n')
            (d / "design-worker.js").write_text('import { PARTS } from "./parts.js";\n')
            (d / "design.js").write_text('new Worker(new URL("./design-worker.js", import.meta.url), { type: "module" });\n')
            (self.t / "b.js").write_text('export const b = () => import("../machinability/design-reader/design.js");\n')
            (self.t / "a.js").write_text('import { b } from "./b.js";\nexport const a = b;\n')
            (self.t / "app.js").write_text(APP)
            (self.t / "index.html").write_text(PAGE)
            self.apply()
            self.assertEqual(vs.Versions(self.out).problems(), [])
            self.assertIn(f'"./engine.0.bin?v={h(part)}"', (d / "parts.js").read_text())
            return (d / "design.js").read_text(), (self.t / "index.html").read_text()

        old, new = run(b"1"), run(b"2")
        self.assertNotEqual(old[0], new[0], "the worker's address")
        self.assertNotEqual(old[1], new[1], "the page's app.js address")

    def test_loaders_follow_imports_from_each_page(self):
        lo = vs.Versions(self.out).loaders()
        for name in ("app.js", "a.js", "b.js", "glue.js", "theme.js"):
            self.assertEqual(lo[(self.t / name).resolve()], {self.t.resolve()}, name)

    def test_the_real_pages_of_the_site_are_covered(self):
        # Each Labs tool page links its style sheet and scripts in the forms the patterns know.
        root = HERE.parent.parent
        for page in ("crates/nclint-web/web/index.html", "crates/formulas-web/web/index.html",
                     "crates/postcheck-web/web/index.html",
                     "crates/machinability-web/web/index.html"):
            refs = [m.group(3) for m in vs.HTML_REF.finditer((root / page).read_text(encoding="utf-8"))]
            with self.subTest(page=page):
                self.assertIn("style.css", refs)
                self.assertIn("app.js", refs)
        app = (root / "crates/machinability-web/web/app.js").read_text(encoding="utf-8")
        found = {m.group(3) for m in vs.JS_REF.finditer(app)}
        for name in ("./view.js", "./files.js", "./glue.js", "machinability_web.wasm", "example.step"):
            self.assertIn(name, found)


if __name__ == "__main__":
    unittest.main()
