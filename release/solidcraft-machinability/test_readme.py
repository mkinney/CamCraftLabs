"""Tests of the plugin repository's README and its install screenshots (CamCraftLabs#319).

The README has the sections the issue asks for, in order, with the owner's links; the web page's
address is in one place; and the release tools take small PNG screenshots under docs/install/
that the README shows, and nothing else. Original tests.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import repo_files  # noqa: E402
import workshop  # noqa: E402
import test_workshop  # noqa: E402

README = os.path.join(HERE, "repo", "README.md")
MANIFEST = os.path.join(HERE, "..", "..", "crates", "machinability-plugin", "src", "manifest.rs")
CATALOG = os.path.join(os.path.dirname(MANIFEST), "text", "en.rs")
GUIDE = os.path.join(HERE, "..", "..", "docs", "machinability-plugin.md")
WEB = "https://labs.craftydevs.org/machinability/"


def readme():
    with open(README, encoding="utf-8") as f:
        return f.read()


def catalog():
    """The plugin's English texts by id (#711): manifest.rs names its titles and labels by id."""
    with open(CATALOG, encoding="utf-8") as f:
        rows = re.findall(r'(?m)^    \("([^"]+)", ("(?:[^"\\]|\\.)*")\),$', f.read())
    return {key: json.loads(text) for key, text in rows}


def section(text, title):
    m = re.search(rf"(?ms)^## {re.escape(title)}\n(.*?)(?=^## |\Z)", text)
    return m.group(1) if m else None


def chunk(kind, body):
    """One real PNG chunk: length, type, data, CRC."""
    return len(body).to_bytes(4, "big") + kind + body + zlib.crc32(kind + body).to_bytes(4, "big")


IHDR = chunk(b"IHDR", b"\0\0\0\x01\0\0\0\x01\x08\0\0\0\0")  # 1 x 1 pixel, 8-bit grey
IDAT = chunk(b"IDAT", zlib.compress(b"\0\0"))
# 5 x 5 pixels, 8-bit grey, interlaced: the seven passes are 1x1, 1x1, 2x1, 1x2, 3x1, 2x3 and 5x2
# pixels, and each row has a filter byte, so 2 + 2 + 3 + 4 + 4 + 9 + 12 = 36 bytes.
FIVE_INTERLACED = b"\0\0\0\x05\0\0\0\x05\x08\0\0\0\x01"
IEND = chunk(b"IEND", b"")


def png(extra=b""):
    """A real PNG of one pixel, with the extra chunks before its image data."""
    return repo_files.PNG_SIGNATURE + IHDR + extra + IDAT + IEND


class ReadmeText(unittest.TestCase):
    def test_the_sections_come_in_order(self):
        heads = re.findall(r"(?m)^## (.+)$", readme())
        want = ["Install in SolidCraft", "Use it", "Update / remove", "Troubleshooting", "About / credits"]
        self.assertEqual([h for h in heads if h in want], want)

    def test_install_walks_the_solidcraft_screens_one_action_a_step(self):
        steps = section(readme(), "Install in SolidCraft")
        order = ["machinability-<version>.zip", "machinability-work", "**Home**", "**Preferences**",
                 "Cmd+,", "Ctrl+,", "**Extend**", "**Plugins**", "**Install plugin…**", "**Browse…**",
                 "**Install**", "**Installed**", "**OK**", "**Install from URL…**", "**Review package**"]
        at = [steps.find(word) for word in order]
        self.assertNotIn(-1, at, dict(zip(order, at)))
        self.assertEqual(at, sorted(at), "the steps are out of the screens' order")
        numbered = re.findall(r"(?m)^(\d+)\. ", steps)
        self.assertEqual(numbered, [str(n) for n in range(1, len(numbered) + 1)])
        self.assertIn("Do not\n   unzip it", steps)
        self.assertIn("0.60.2", steps)

    def test_the_guide_tells_the_readme_install_order(self):
        # The README installs the zip first and then names Install from URL; the guide says so.
        steps = section(readme(), "Install in SolidCraft")
        self.assertLess(steps.find("**Install plugin…**"), steps.find("**Install from URL…**"))
        with open(GUIDE, encoding="utf-8") as f:
            guide = f.read()
        self.assertIn("release repository's README gives it after the zip steps", guide)
        self.assertNotIn("README makes it the main path", guide)

    def test_use_update_and_troubleshooting_are_there(self):
        text = readme()
        use = section(text, "Use it")
        for word in ("**Inspect**", "**Machinability**", "**Rate**", "**Fix corners**", "**Rate again**"):
            self.assertIn(word, use)
        update = section(text, "Update / remove")
        for word in ("**Update to x.y.z**", "**Install plugin…**", "**Update**", "**Remove**"):
            self.assertIn(word, update)
        trouble = section(text, "Troubleshooting")
        for word in ("**Messages**", "Application Support/SolidCraft/logs/solidcraft.log",
                     "%LOCALAPPDATA%\\SolidCraft\\logs\\solidcraft.log", ".local/share/solidcraft/logs/solidcraft.log",
                     "**Show advanced fuel and memory limits**", "**Max plugin memory (MiB)**", "**Apply**",
                     "128 MiB", "256 host calls", "30000 ms", "100,000,000,000 fuel"):
            self.assertIn(word, trouble)

    def test_the_install_screen_and_the_menu_match_the_manifest(self):
        # The README tells the user what to read on the permission screen, so its count of
        # SolidCraft commands follows the plugin's manifest.rs (it went from 6 to 11 with #312).
        with open(MANIFEST, encoding="utf-8") as f:
            code = f.read()
        size, body = re.search(r"pub const COMMANDS: \[&str; (\d+)\] = \[(.*?)\];", code, re.S).groups()
        commands = re.findall(r'"([a-z_]+\.[a-z_]+)"', body)
        self.assertEqual(len(commands), int(size))
        words = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
                 "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen",
                 "eighteen", "nineteen", "twenty"]
        self.assertLess(len(commands), len(words), "spell out the new command count here")
        steps = " ".join(section(readme(), "Install in SolidCraft").split())
        self.assertIn(f"{words[len(commands)]} SolidCraft commands", steps)
        # Design storage (#398) is a line of its own on the install screen.
        capabilities = re.search(r'"capabilities": \[(.*?)\]', code).group(1)
        if '"storage@0.1"' in capabilities:
            self.assertIn("data in the design", steps)
            # So step 2 speaks of the plugin's files only: the design holds data of its own.
            self.assertNotIn("nothing anywhere else", steps)
            self.assertIn("All the files that the plugin writes go there", steps)
        # Every Plugins-menu entry and hole/radius button of the manifest is named in Use it:
        # every entry that is not "Panel only", but `changed`, which runs by itself (#395 added
        # the two intent entries to the menu).
        use = " ".join(section(readme(), "Use it").split())
        # An entry's id is a string or a constant (`crate::intent::EDIT_ENTRY`, #396).
        # Its title and text are ids of the catalog; an id without a text is a KeyError here.
        text = catalog()
        size, body = re.search(r"pub const ENTRIES: [^=]*; (\d+)\] = \[(.*?)\n\];", code, re.S).groups()
        entries = re.findall(r'\(\s*"?([\w:-]+)"?,\s*"([^"]+)",\s*"([^"]+)",?\s*\)', body)
        self.assertEqual(len(entries), int(size))
        titles = {name: text[title] for name, title, what in entries
                  if not text[what].startswith("Panel only")}
        titles.pop("changed")
        self.assertIn("set-intent", titles)
        self.assertIn("crate::intent::EDIT_ENTRY", titles)
        for title in titles.values():
            self.assertIn(f"**{title}**", use)
        size, body = re.search(r"pub const HOLE_BUTTONS: [^=]*; (\d+)\] = \[(.*?)\];", code, re.S).groups()
        buttons = re.findall(r'\("fix-[a-z-]+", "([^"]+)"\)', body)
        self.assertEqual(len(buttons), int(size))
        for label in buttons:
            self.assertIn(f"**{text[label]}**", use)
        # The ribbon step names every ribbon button of the manifest, in its tab (#384 added
        # "Fix finding" next to Rate and Fix corners).
        tab = re.search(r'pub const RIBBON_TAB: &str = "([^"]+)";', code).group(1)
        ribbon = re.search(r"pub const RIBBON_LABELS: [^=]*= \[(.*?)\];", code, re.S).group(1)
        labels = [text[label] for label in re.findall(r',\s*"([^"]+)"\)', ribbon)]
        self.assertEqual(len(labels), len(re.findall(r"\(", ribbon)), ribbon)
        step = re.search(r"ribbon's \*\*(.+?)\*\* tab, the \*\*Machinability\*\* group has (.+?)\.", use)
        self.assertIsNotNone(step, "the Use it ribbon step is missing")
        self.assertEqual(step.group(1), tab)
        self.assertEqual(re.findall(r"\*\*(.+?)\*\*", step.group(2)), labels)

    def test_the_owner_links_and_the_independence_line(self):
        text = readme()
        about = section(text, "About / credits")
        for link in ("https://github.com/NeoTech/Camcraft", "https://github.com/NeoTech)", "https://solidcraft.io/",
                     "https://github.com/tangency-labs/solidcraft"):
            self.assertIn(link, about)
        self.assertIn("Andreas Pettersson", about)
        self.assertIn("not made, reviewed or endorsed by SolidCraft's makers, Tangency\nLabs", about)
        self.assertIn("https://solidcraft.io/", text.split("## ")[0], "SolidCraft is linked at the top too")

    def test_the_web_page_address_is_in_one_place(self):
        text = readme()
        self.assertEqual(text.count(WEB), 1, "the address may change: keep it in the one [web] link")
        self.assertIn(f"[web]: {WEB}\n", text)
        self.assertNotIn("craftydevs.org/camcraft/labs/", text, "the page moved to labs.craftydevs.org (#338)")
        self.assertIn("Try it without installing: [drop a STEP file in your browser][web]", text)

    def test_the_readmes_pictures_and_the_issue_forms_ship_in_the_template(self):
        # CamCraftLabs#222: refresh() removes a file the template does not
        # have, so the plugin repository's README screenshots and issue forms
        # are reviewed files here, and the README shows what the template ships.
        shipped = repo_files.files_of(os.path.join(HERE, "repo"))
        read = readme()
        pictures = sorted(n for n in shipped if n.startswith("docs/images/"))
        forms = sorted(n for n in shipped if n.startswith(".github/ISSUE_TEMPLATE/"))
        self.assertTrue(pictures and forms)
        for picture in sorted(set(pictures) - set(workshop.GALLERY["machinability"])):  # gallery: the Workshop's
            self.assertIn(picture, read, f"the template ships {picture}, the README does not show it")
        for name in pictures + forms:
            self.assertIn(name, repo_files.ALLOWED, name)
        for name in sorted(repo_files.EXTRAS["machinability"]):
            self.assertIn(name, shipped, f"{name} is allowed but the template does not ship it")

    def test_the_picture_notes_name_one_plugin_version(self):
        # The pictures are retaken as a set (#384: v0.2.2), so the note under them and the note
        # under the install screen name the same version, and no second note is left behind.
        text = " ".join(readme().split())
        taken = re.findall(r"with the plugin at v(\d+\.\d+\.\d+)", text)
        self.assertEqual(len(taken), 1, taken)
        update = re.findall(r"The picture shows an update from v[\d.]+ to v(\d+\.\d+\.\d+)", text)
        self.assertEqual(update, taken)

    def test_the_readme_passes_the_public_files_check(self):
        with tempfile.TemporaryDirectory() as repo:
            subprocess.run(["sh", os.path.join(HERE, "make-repo.sh"), repo], check=True, capture_output=True)
            test_workshop.add_to(repo)
            repo_files.only_allowed(repo)


class Screenshots(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.repo = os.path.join(self.tmp, "repo")
        subprocess.run(["sh", os.path.join(HERE, "make-repo.sh"), self.repo], check=True, capture_output=True)
        test_workshop.add_to(self.repo)
        os.makedirs(os.path.join(self.repo, "docs", "install"))

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def add(self, rel, data, link=True):
        with open(os.path.join(self.repo, rel), "wb") as f:
            f.write(data)
        if link:
            with open(os.path.join(self.repo, "README.md"), "a", encoding="utf-8") as f:
                f.write(f"\n![a step]({rel})\n")

    def test_a_small_linked_png_goes_public(self):
        self.add("docs/install/01-home.png", png())
        self.add("docs/install/02-preferences.png", png())
        repo_files.only_allowed(self.repo)
        self.assertEqual(repo_files.images_of(self.repo), {"docs/install/01-home.png", "docs/install/02-preferences.png"})

    def test_a_large_png_is_refused(self):
        self.add("docs/install/01-home.png", png(extra=chunk(b"tEXt", b"Pad\0" + b"x" * repo_files.IMAGE_MAX_BYTES)))
        with self.assertRaisesRegex(SystemExit, "at most 307200"):
            repo_files.only_allowed(self.repo)

    def test_a_file_that_is_not_a_png_is_refused(self):
        self.add("docs/install/01-home.png", b"GIF89a" + b"\0" * 10)
        with self.assertRaisesRegex(SystemExit, "is not a PNG"):
            repo_files.only_allowed(self.repo)

    def test_a_png_that_is_not_whole_is_refused(self):
        sig, whole = repo_files.PNG_SIGNATURE, png()
        for name, data, why in (("signature alone", sig, "not a whole PNG"),
                                ("no IHDR", sig + IDAT + IEND, "not a whole PNG"),
                                ("no IDAT", sig + IHDR + IEND, "not a whole PNG"),
                                ("no IEND", sig + IHDR + IDAT, "not a whole PNG"),
                                ("bytes after IEND", whole + b"more", "not a whole PNG"),
                                ("cut off in IEND", whole[:-3], "cut-off PNG"),
                                ("cut off in IDAT", whole[:-len(IEND) - 5], "cut-off PNG"),
                                ("a changed byte", whole.replace(IDAT, IDAT[:-5] + b"?" + IDAT[-4:]), "damaged")):
            with self.subTest(case=name):
                self.add("docs/install/01-home.png", data)
                with self.assertRaisesRegex(SystemExit, why):
                    repo_files.only_allowed(self.repo)

    def test_a_png_with_a_broken_header_or_image_data_is_refused(self):
        # Each chunk has a right CRC here: only a look at what the chunks hold finds these.
        sig, packed = repo_files.PNG_SIGNATURE, zlib.compress(b"\0\0")
        for name, data in (("empty IHDR", sig + chunk(b"IHDR", b"") + IDAT + IEND),
                           ("IDAT is not zlib", sig + IHDR + chunk(b"IDAT", b"not zlib") + IEND),
                           ("empty IDAT", sig + IHDR + chunk(b"IDAT", b"") + IEND),
                           ("IDAT holds nothing", sig + IHDR + chunk(b"IDAT", zlib.compress(b"")) + IEND),
                           ("cut-off stream", sig + IHDR + chunk(b"IDAT", packed[:-3]) + IEND),
                           ("bytes after the stream", sig + IHDR + chunk(b"IDAT", packed + b"more") + IEND),
                           ("a pixel too few", sig + IHDR + chunk(b"IDAT", zlib.compress(b"\0")) + IEND),
                           ("a pixel too many", sig + IHDR + chunk(b"IDAT", zlib.compress(b"\0\0\0")) + IEND),
                           ("no width", sig + chunk(b"IHDR", bytes(7) + b"\x01\x08" + bytes(4)) + IDAT + IEND),
                           ("interlaced, no pixel", sig + chunk(b"IHDR", IHDR[8:20] + b"\x01")
                            + chunk(b"IDAT", zlib.compress(b"\0")) + IEND),
                           ("interlaced, a byte too few", sig + chunk(b"IHDR", FIVE_INTERLACED)
                            + chunk(b"IDAT", zlib.compress(bytes(35))) + IEND),
                           ("interlaced, a byte too many", sig + chunk(b"IHDR", FIVE_INTERLACED)
                            + chunk(b"IDAT", zlib.compress(bytes(37))) + IEND),
                           ("no such interlace method", sig + chunk(b"IHDR", IHDR[8:20] + b"\x02") + IDAT + IEND),
                           ("no such colour type", sig + chunk(b"IHDR", IHDR[8:17] + b"\x05" + bytes(3)) + IDAT
                            + IEND)):
            with self.subTest(case=name):
                self.add("docs/install/01-home.png", data)
                with self.assertRaisesRegex(SystemExit, "no readable picture"):
                    repo_files.only_allowed(self.repo)

    def test_a_header_value_or_row_filter_png_does_not_have_is_refused(self):
        # The image data has the right size each time. 3071 x 1024: row 700 is in the second read.
        one, wide = IHDR[8:16], (3071).to_bytes(4, "big") + (1024).to_bytes(4, "big")
        for name, header, raw in (("compression method 1", one + b"\x08\0\x01\0\0", bytes(2)),
                                  ("filter method 1", one + b"\x08\0\0\x01\0", bytes(2)),
                                  ("7-bit grey", one + b"\x07\0\0\0\0", bytes(2)),
                                  ("4-bit RGB", one + b"\x04\x02\0\0\0", bytes(3)),
                                  ("16-bit palette", one + b"\x10\x03\0\0\0", bytes(3)),
                                  ("row filter 5", IHDR[8:21], b"\x05\0"),
                                  ("in the second read", wide + IHDR[16:21],
                                   bytes(700 * 3072) + b"\x05" + bytes(324 * 3072 - 1)),
                                  ("in the second pass", FIVE_INTERLACED, bytes(2) + b"\x05" + bytes(33))):
            with self.subTest(case=name), self.assertRaisesRegex(SystemExit, "no readable picture"):
                self.add("docs/install/01-home.png", repo_files.PNG_SIGNATURE + chunk(b"IHDR", header)
                         + chunk(b"IDAT", zlib.compress(raw)) + IEND)
                repo_files.only_allowed(self.repo)

    def test_image_data_in_two_chunks_or_over_one_read_goes_public(self):
        # 3071 x 1024 pixels, 8-bit grey: each row is a filter byte and 3071 pixels, 3 MiB in all.
        header = chunk(b"IHDR", (3071).to_bytes(4, "big") + (1024).to_bytes(4, "big") + IHDR[16:21])
        raw = b"\0" * (1024 * 3072)
        self.assertGreater(len(raw), 2 * repo_files.IMAGE_TEXT_MAX_BYTES)
        big = zlib.compress(raw)
        self.add("docs/install/01-home.png", repo_files.PNG_SIGNATURE + header + chunk(b"IDAT", big[:9])
                 + chunk(b"IDAT", big[9:]) + IEND)
        repo_files.only_allowed(self.repo)

    def test_rows_of_part_bytes_and_interlaced_pictures_go_public(self):
        # 3 x 2 pixels. 1-bit palette: a row is a filter byte and 3 bits, filled up to one byte.
        # 8-bit RGB + alpha: a filter byte and 12 bytes. Interlaced 1 x 1: its one pass is one row.
        three_by_two = b"\0\0\0\x03\0\0\0\x02"
        palette = chunk(b"PLTE", bytes(6))
        for name, header, extra, size in (("1-bit palette", three_by_two + b"\x01\x03\0\0\0", palette, 2 * 2),
                                          ("RGB + alpha", three_by_two + b"\x08\x06\0\0\0", b"", 2 * 13),
                                          ("interlaced", IHDR[8:20] + b"\x01", b"", 2),
                                          ("interlaced 5 x 5", FIVE_INTERLACED, b"", 36)):
            with self.subTest(case=name):
                self.add("docs/install/01-home.png", repo_files.PNG_SIGNATURE + chunk(b"IHDR", header) + extra
                         + chunk(b"IDAT", zlib.compress(bytes(size))) + IEND)
                repo_files.only_allowed(self.repo)

    def test_a_local_path_in_a_png_text_chunk_is_refused(self):
        # zlib hides the path from a look at the raw bytes: the check inflates zTXt and compressed iTXt.
        for path in (b"/Users/example/Desktop/shot.png", b"C:\\Users\\Example\\Documents\\project\\shot.png"):
            for name, body in (("tEXt", b"Source\0" + path), ("zTXt", b"Source\0\0" + zlib.compress(path)),
                               ("iTXt", b"Source\0\x01\0en\0\0" + zlib.compress(path))):
                with self.subTest(chunk=name, path=path):
                    self.add("docs/install/01-home.png", png(extra=chunk(name.encode(), body)))
                    with self.assertRaisesRegex(SystemExit, "a local path"):
                        repo_files.only_allowed(self.repo)

    def test_clean_compressed_text_goes_public_and_a_broken_one_is_refused(self):
        self.add("docs/install/01-home.png", png(extra=chunk(b"zTXt", b"Software\0\0" + zlib.compress(b"SolidCraft"))))
        repo_files.only_allowed(self.repo)
        self.add("docs/install/01-home.png", png(extra=chunk(b"zTXt", b"Source\0\0not zlib")), link=False)
        with self.assertRaisesRegex(SystemExit, "does not inflate"):
            repo_files.only_allowed(self.repo)

    def test_bytes_after_the_zlib_stream_or_a_cut_off_stream_are_refused(self):
        # Only the first zlib stream is inflated, so a second one after it would hide a path.
        hidden = zlib.compress(b"ok") + zlib.compress(b"/Users/example/Desktop/shot.png")
        for name, packed in (("trailing stream", hidden), ("cut off", zlib.compress(b"SolidCraft")[:-3])):
            with self.subTest(case=name):
                self.add("docs/install/01-home.png", png(extra=chunk(b"zTXt", b"Source\0\0" + packed)))
                with self.assertRaisesRegex(SystemExit, "does not inflate"):
                    repo_files.only_allowed(self.repo)

    def test_other_names_and_places_are_refused(self):
        self.add("docs/install/Home Shot.png", png(), link=False)
        with self.assertRaisesRegex(SystemExit, "extra \\['docs/install/Home Shot.png'\\]"):
            repo_files.only_allowed(self.repo)
        os.remove(os.path.join(self.repo, "docs/install/Home Shot.png"))
        self.add("docs/home.png", png(), link=False)
        with self.assertRaisesRegex(SystemExit, "extra \\['docs/home.png'\\]"):
            repo_files.only_allowed(self.repo)

    def test_a_screenshot_the_readme_does_not_show_is_refused(self):
        self.add("docs/install/01-home.png", png(), link=False)
        with self.assertRaisesRegex(SystemExit, "does not show: \\['docs/install/01-home.png'\\]"):
            repo_files.only_allowed(self.repo)

    def test_a_readme_picture_with_no_file_is_refused(self):
        with open(os.path.join(self.repo, "README.md"), "a", encoding="utf-8") as f:
            f.write("\n![Home](docs/install/01-home.png)\n")
        with self.assertRaisesRegex(SystemExit, "not docs/install/ screenshots"):
            repo_files.only_allowed(self.repo)

    def test_the_template_pictures_get_the_same_checks(self):
        # The docs/images/ pictures of #222: real PNGs, no hidden path, shown by the README. They
        # are named one by one, so the size limit of docs/install/ does not apply to them.
        rel = "docs/images/05-rated-score-and-findings.png"  # one over that limit
        with open(os.path.join(self.repo, rel), "rb") as f:
            good = f.read()
        self.assertGreater(len(good), repo_files.IMAGE_MAX_BYTES)
        repo_files.only_allowed(self.repo)
        hidden = chunk(b"zTXt", b"Source\0\0" + zlib.compress(b"/Users/example/Desktop/shot.png"))
        for data, why in ((png(extra=hidden), "a local path"), (b"GIF89a", "is not a PNG")):
            with self.subTest(why=why):
                self.add(rel, data, link=False)
                with self.assertRaisesRegex(SystemExit, why):
                    repo_files.only_allowed(self.repo)
        self.add(rel, good, link=False)
        page = os.path.join(self.repo, "README.md")
        with open(page, encoding="utf-8") as f:
            text = f.read()
        with open(page, "w", encoding="utf-8") as f:
            f.write(text.replace(rel, "docs/images/08-clean-part-no-problems.png"))
        with self.assertRaisesRegex(SystemExit, "does not show: .*05-rated-score"):
            repo_files.only_allowed(self.repo)

    def test_refresh_copies_the_screenshots_and_does_not_call_them_dropped(self):
        template = os.path.join(self.tmp, "template")
        shutil.copytree(os.path.join(HERE, "repo"), template)
        os.makedirs(os.path.join(template, "docs", "install"))
        with open(os.path.join(template, "docs/install/01-home.png"), "wb") as f:
            f.write(png())
        with open(os.path.join(template, "README.md"), "a", encoding="utf-8") as f:
            f.write("\n![Home](docs/install/01-home.png)\n")
        self.add("docs/install/09-old.png", png())  # a screenshot the new template no longer has
        dropped = repo_files.refresh(self.repo, template, os.path.join(HERE, "..", "..", "LICENSE"))
        self.assertEqual(dropped, [])
        self.assertEqual(repo_files.images_of(self.repo), {"docs/install/01-home.png"})
        with self.assertRaisesRegex(SystemExit, "missing .*solidcraft-workshop.json"):  # refresh drops it (#558)
            repo_files.only_allowed(self.repo)
        test_workshop.add_to(self.repo)
        repo_files.only_allowed(self.repo)


if __name__ == "__main__":
    unittest.main()
