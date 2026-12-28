"""A broken newest page of nc2sc or pdf2sc never stops the site: the good one before it is taken (tool_pages.py,
CamCraftLabs#1425). Each case is a page that a check of the finished site refuses. Our own synthetic pages, no network.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
"""

import io
import sys
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import pages  # noqa: E402
import tool_pages as tp  # noqa: E402
import topbar  # noqa: E402
import versions  # noqa: E402
from test_tool_pages import NEW, OLD, FakeGitHub, Site, files, pack  # noqa: E402

V, WRONG = f"?v={NEW[:12]}".encode(), b"?v=000000000000"


def damaged(content: dict[str, bytes]) -> bytes:
    """A page file whose first files are whole and whose compressed bytes are damaged further on."""
    data = bytearray(pack({"a.txt": bytes(range(256)) * 800, **content}))
    data[len(data) // 2:len(data) // 2 + 64] = b"\xff" * 64
    return bytes(data)


def odd_member() -> bytes:
    """A file "x" and a file "x/y": they cannot both be there."""
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as tar:
        for name in ("x", "x/y"):
            tar.addfile(tarfile.TarInfo(name))
    return out.getvalue()


def broken() -> dict[str, bytes]:
    """Name -> the bytes of a newest page that must not be taken."""
    good = files(NEW)
    html, app = good["index.html"], good["app.js"]

    def page(**changed: bytes) -> bytes:
        return pack(good | {k.replace("_", ".", 1): v for k, v in changed.items()})

    return {
        "wrong version of an import": page(app_js=app.replace(b"b.js" + V, b"b.js" + WRONG)),
        "wrong version of a worker": page(app_js=app.replace(b"w.js" + V, b"w.js" + WRONG)),
        "wrong version of the style": page(index_html=html.replace(b"style.css" + V, b"style.css" + WRONG)),
        "wrong version in a second page": page(more_html=html.replace(b"style.css" + V, b"style.css" + WRONG)),
        "index.html is not UTF-8": page(index_html=b"\xff"),
        "app.js is not UTF-8": page(app_js=b"\xff"),
        "an .mjs file is not UTF-8": page(c_mjs=b"\xff"),
        "damaged in the middle": damaged(good),
        "a file and a folder of one name": odd_member(),
        "an import that is not there": page(b_js=b'import "./gone.js' + V + b'";\n'),
        "a file of another tool": page(b_js=b'fetch("../nclint-web/app.js");\n'),
        "a link to its own folder by an odd name": page(index_html=html.replace(b"licences.txt", b"../page/licences.txt")),
        "a menu of its own": page(index_html=html.replace(b"<main>", b'<nav id="labs-bar"></nav><main>')),
        "two bodies": page(index_html=html.replace(b"<main>", b"<body><main>")),
        "no end of the head": page(index_html=html.replace(b"</head>", b"")),
    }


class Fallback(Site):
    def test_each_broken_newest_page_leaves_the_one_before_it(self):
        for name, data in broken().items():
            with self.subTest(name), tempfile.TemporaryDirectory() as t, redirect_stdout(io.StringIO()) as said:
                gh = FakeGitHub()
                gh.add(NEW, 0, data)
                gh.add(OLD, 1)
                self.assertEqual(tp.newest("nc2sc", gh.repo, Path(t), gh, lambda s: None).commit, OLD)
                self.assertIn(f"::warning::nc2sc-page-{NEW}.tar.gz is not taken", said.getvalue())
                self.assertEqual(len(said.getvalue().splitlines()), 1)

    def test_a_file_of_a_commit_that_github_does_not_know_is_passed_over(self):
        self.gh.add(NEW, 0)
        self.gh.add(OLD, 1)

        def ask(*a):
            if f"/compare/{NEW}" in a[1]:
                raise tp.ToolPageError("gh api: gh: Not Found (HTTP 404)")
            return self.gh(*a)

        self.assertEqual(tp.newest("nc2sc", self.gh.repo, self.tmp, ask, lambda s: None).commit, OLD)

    def test_the_whole_site_is_built_with_the_older_page(self):
        self.gh.add(NEW, 0, broken()["wrong version of an import"])
        self.gh.add(OLD, 1)
        out = self.build()
        self.assertEqual(tp.problems(out) + topbar.problems(out) + versions.Versions(out).problems(), [])
        self.assertIn(f"nc2sc/{OLD[:12]}/app.js", pages.stage(out, self.tmp / "pages"))
        self.assertIn(OLD[:12], (out / "nc2sc/index.html").read_text())

    def test_only_broken_pages_stop_the_build(self):
        self.gh.add(NEW, 0, broken()["app.js is not UTF-8"])
        with self.only_nc2sc(), self.assertRaises(tp.NoPage):
            tp.take(self.tmp, {}, False, self.gh, lambda s: None)
        self.assertEqual(list(self.tmp.iterdir()), [])

    def test_a_local_file_goes_through_the_same_checks(self):
        file = self.tmp / f"nc2sc-page-{NEW}.tar.gz"
        file.write_bytes(broken()["damaged in the middle"])
        with self.only_nc2sc(), self.assertRaises(tp.ToolPageError):
            tp.take(self.tmp / "out", {"nc2sc": file}, False, self.gh, lambda s: None)
        self.assertFalse((self.tmp / "out").exists())


# The base class brings its own tests; they run in test_tool_pages.py.
for _name in [n for n in dir(Site) if n.startswith("test_")]:
    setattr(Fallback, _name, None)
del Site


if __name__ == "__main__":
    unittest.main()
