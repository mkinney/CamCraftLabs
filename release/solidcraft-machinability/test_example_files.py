"""Tests of the release check for the examples folder (CamCraftLabs#1643). The design and the STEP file
are the ones of our own test part `clean`; the pictures are one pixel. Original tests."""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import example_files  # noqa: E402
import repo_files  # noqa: E402
import test_workshop  # noqa: E402
from test_screenshots import png  # noqa: E402

ROOT = os.path.join(HERE, "..", "..")
DESIGN = os.path.join(ROOT, "tools", "solidcraft-parts", "designs", "clean.sc")
STEP = os.path.join(ROOT, "data", "machinability", "solidcraft", "clean.step")
PAGE = "# Examples\n\n[Back](../README.md)\n\n![A plate](1-plate.png)\n\n[design](1-plate.sc), [STEP](1-plate.step)\n"


class Examples(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp)
        self.repo = os.path.join(self.tmp, "repo")
        subprocess.run(["sh", os.path.join(HERE, "make-repo.sh"), self.repo], check=True, capture_output=True)
        test_workshop.add_to(self.repo)
        self.folder = os.path.join(self.repo, "examples")
        shutil.rmtree(self.folder, ignore_errors=True)
        os.makedirs(self.folder)
        shutil.copyfile(DESIGN, os.path.join(self.folder, "1-plate.sc"))
        shutil.copyfile(STEP, os.path.join(self.folder, "1-plate.step"))
        self.write("1-plate.png", png())
        self.write("README.md", PAGE.encode())
        # The plugin's README shows pictures of the real examples, which are not in this folder.
        readme = os.path.join(self.repo, "README.md")
        with open(readme, encoding="utf-8") as f:
            text = re.sub(r"!\[[^\]]*\]\(examples/[^)]*\)\n", "", f.read())
        with open(readme, "w", encoding="utf-8") as f:
            f.write(text)

    def write(self, name, data):
        with open(os.path.join(self.folder, name), "wb") as f:
            f.write(data)

    def refused(self, why):
        with self.assertRaisesRegex(SystemExit, why):
            repo_files.only_allowed(self.repo)

    def test_a_page_with_its_files_goes_public(self):
        repo_files.only_allowed(self.repo)

    def test_the_readme_may_show_an_example(self):
        with open(os.path.join(self.repo, "README.md"), "a", encoding="utf-8") as f:
            f.write("\n![A plate](examples/1-plate.png)\n")
        repo_files.only_allowed(self.repo)

    def test_the_plugins_readme_shows_three_examples_and_its_links_have_files(self):
        # The repository as a release writes it: a relative link is a path in that repository.
        repo = os.path.join(self.tmp, "as-released")
        subprocess.run(["sh", os.path.join(HERE, "make-repo.sh"), repo], check=True, capture_output=True)
        with open(os.path.join(repo, "README.md"), encoding="utf-8") as f:
            links = example_files.LINK.findall(f.read())
        files = [link for link in links if not link.startswith("#")]
        self.assertEqual([link for link in files if not os.path.isfile(os.path.join(repo, link))], [])
        self.assertEqual(len([link for link in files if re.fullmatch(r"examples/.*\.png", link)]), 3)
        self.assertIn(example_files.PAGE, files)

    def test_a_link_with_no_file_and_a_file_with_no_link_are_refused(self):
        self.write("2-block.step", b"ISO-10303-21;\n")
        self.refused(r"files with no link \['examples/2-block.step'\]")
        os.remove(os.path.join(self.folder, "2-block.step"))
        os.remove(os.path.join(self.folder, "1-plate.png"))
        self.refused(r"links with no file \['examples/1-plate.png'\]")

    def test_files_without_a_page_and_other_files_are_refused(self):
        self.write("notes.txt", b"x")
        self.refused(r"extra \['examples/notes.txt'\]")
        os.remove(os.path.join(self.folder, "notes.txt"))
        os.remove(os.path.join(self.folder, "README.md"))
        self.refused("has no examples/README.md")

    def test_a_local_path_packed_in_a_design_is_refused(self):
        path = os.path.join(self.folder, "1-plate.sc")
        with zipfile.ZipFile(path, "a", zipfile.ZIP_DEFLATED) as design:
            design.writestr("extra.json", '{"from": "/home/example/part.sc"}' + " " * 200)
        with open(path, "rb") as f:
            self.assertNotIn(b"/home/example", f.read())
        self.refused("extra.json looks like it holds a local path")

    def test_a_design_that_is_no_zip_and_a_large_file_are_refused(self):
        self.write("1-plate.sc", b"text")
        self.refused("no zip")
        shutil.copyfile(DESIGN, os.path.join(self.folder, "1-plate.sc"))
        self.write("1-plate.step", b"\n" * (1024 * 1024 + 1))
        self.refused("1-plate.step is over")

    def test_a_refresh_does_not_call_the_examples_dropped(self):
        template = os.path.join(self.tmp, "template")
        shutil.copytree(os.path.join(HERE, "repo"), template)
        self.assertEqual(repo_files.refresh(self.repo, template, os.path.join(ROOT, "LICENSE")), [])


if __name__ == "__main__":
    unittest.main()
