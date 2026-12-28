"""A page of the translated guide names the CamCraft release that it was translated from.

Provenance: our own tests.
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import docs_full_lib as fl  # noqa: E402
import docs_full_parts as fp  # noqa: E402
import docs_lib as dl  # noqa: E402

RELEASE = "bd18d80c222137b0524f2539fe69a41881d2aeb4"


class ReleaseNameTests(unittest.TestCase):
    def test_a_release_has_its_name_and_its_commit(self):
        self.assertEqual(fp.source_link(RELEASE),
                         f'v0.34.0 (<a href="{fl.REPO}/tree/{RELEASE}"><code>{RELEASE[:10]}</code></a>)')

    def test_another_commit_has_no_name(self):
        self.assertEqual(fp.source_link("0" * 40), f'<a href="{fl.REPO}/tree/{"0" * 40}"><code>{"0" * 10}</code></a>')

    def test_a_file_that_is_no_release_is_an_error(self):
        for name, text in (("v0.34.0.txt", "bd18d80c22"), ("main.txt", RELEASE)):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp:
                (Path(tmp) / name).write_text(text)
                with self.assertRaises(dl.DocsError):
                    fp.releases(Path(tmp))


if __name__ == "__main__":
    unittest.main()
