"""Translation worksheet contracts; provenance: our #711 English catalogs."""

import csv
import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import worksheet as tool


class WorksheetTests(unittest.TestCase):
    def test_real_catalogs_have_blank_translations_and_preserve_every_entry(self):
        for plugin in tool.PLUGINS:
            with self.subTest(plugin=plugin):
                entries = tool.catalog(plugin)
                rows = list(csv.DictReader(io.StringIO(tool.worksheet(entries)), delimiter="\t"))
                self.assertGreater(len(rows), 100)
                self.assertEqual({r["id"]: r["english"] for r in rows}, entries)
                self.assertTrue(all(r["translation"] == "" for r in rows))
                self.assertEqual([r["id"] for r in rows], sorted(entries))
                field = next(r for r in rows if r["id"] == "error.field")
                self.assertEqual(field["placeholders"], "{field} {reason}")

    def test_tsv_roundtrip_and_placeholder_order(self):
        text = 'A\t"quoted" line\n{z} {a} {z}'
        rows = list(csv.reader(io.StringIO(tool.worksheet({"x": text})), delimiter="\t"))
        self.assertEqual(rows[1], ["x", text, "{a} {z}", ""])

    def test_existing_files_and_symlinks_are_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "review.tsv"
            path.write_text("human work", encoding="utf-8")
            link = Path(tmp) / "link.tsv"
            link.symlink_to(path)
            broken = Path(tmp) / "broken.tsv"
            broken.symlink_to(Path(tmp) / "absent")
            for output in (path, link, broken):
                with self.subTest(output=output.name), patch("sys.stderr", new_callable=io.StringIO):
                    with self.assertRaises(SystemExit) as error:
                        tool.main(["--plugin", "moldability", "--out", str(output)])
                    self.assertEqual(error.exception.code, 1)
            self.assertEqual(path.read_text(encoding="utf-8"), "human work")

    def test_cli_output_matches_stdout(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "new.tsv"
            with patch("sys.stdout", new_callable=io.StringIO) as stdout:
                self.assertEqual(tool.main(["--plugin", "moldability"]), 0)
            self.assertEqual(tool.main(["--plugin", "moldability", "--out", str(path)]), 0)
            self.assertEqual(path.read_text(encoding="utf-8"), stdout.getvalue())

    def test_bad_source_is_refused_before_output_creation(self):
        samples = [
            "",
            "[]",
            "not json",
            '{"a": ""}',
            '{"a": 5}',
            '{"": "x"}',
            '{"a": "one", "a": "two"}',
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "crates/moldability-plugin/locales"
            folder.mkdir(parents=True)
            for sample in samples:
                (folder / "en.json").write_text(sample, encoding="utf-8")
                with self.subTest(sample=sample), self.assertRaises(ValueError):
                    tool.catalog("moldability", root)
            with patch.object(tool, "catalog", side_effect=ValueError("bad source")):
                with patch("sys.stderr", new_callable=io.StringIO), self.assertRaises(SystemExit):
                    tool.main(["--plugin", "moldability", "--out", str(root / "out.tsv")])
            self.assertFalse((root / "out.tsv").exists())

    def test_the_catalog_keys_are_not_translated(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "crates/moldability-plugin/locales"
            folder.mkdir(parents=True)
            (folder / "en.json").write_text(
                '{"_note": "not reviewed", "_reviewed": "x", "a": "One"}', encoding="utf-8"
            )
            self.assertEqual(tool.catalog("moldability", root), {"a": "One"})

    def test_split_catalog_is_collected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "crates/machinability-plugin/src/text"
            (folder / "en").mkdir(parents=True)
            (folder / "en.rs").write_text("// module declarations\n", encoding="utf-8")
            (folder / "en/a.rs").write_text('("a", "One"),\n', encoding="utf-8")
            (folder / "en/b.rs").write_text('("b", "Two"),\n', encoding="utf-8")
            self.assertEqual(tool.catalog("machinability", root), {"a": "One", "b": "Two"})


if __name__ == "__main__":
    unittest.main()
