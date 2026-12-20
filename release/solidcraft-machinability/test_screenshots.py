"""Tests of the plugin repository's install screenshots (CamCraftLabs#319).

The release tools take small PNG screenshots under docs/install/ that the README shows, and
nothing else. The README's text has its own tests (test_readme.py). Original tests.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import repo_files  # noqa: E402
import test_workshop  # noqa: E402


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
        # A shipped picture that solidcraft-workshop.json does not list must be shown by the README.
        page = os.path.join(self.repo, "README.md")
        with open(page, encoding="utf-8") as f:
            text = f.read()
        with open(page, "w", encoding="utf-8") as f:
            f.write(text.replace("docs/images/03-permission-screen.png", "docs/images/02-install-from-github.png"))
        with self.assertRaisesRegex(SystemExit, "does not show: .*03-permission-screen"):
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
