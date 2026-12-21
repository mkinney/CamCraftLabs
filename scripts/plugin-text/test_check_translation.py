"""Worksheet validation tests; provenance: our CamCraftLabs#711 exchange format."""

import csv
import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import check_translation as tool


class TranslationTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.original = Path(self.tmp.name) / "original.tsv"
        self.returned = Path(self.tmp.name) / "returned.tsv"
        self.rows = [
            ["a", "Field {field}: {reason} {field}", "{field} {reason}", ""],
            ["b", 'A\t"quoted"\nline', "", ""],
        ]
        self.write(self.original, self.rows)
        self.translated = [
            [*self.rows[0][:3], "{reason}: {field} et {field}"],
            [*self.rows[1][:3], 'Une\t"ligne"\ncitée'],
        ]

    def write(self, path, rows):
        with path.open("w", encoding="utf-8", newline="") as stream:
            writer = csv.writer(stream, delimiter="\t")
            writer.writerow(tool.COLUMNS)
            writer.writerows(rows)

    def test_complete_quoted_unicode_sheet_and_reordered_rows(self):
        self.write(self.returned, list(reversed(self.translated)))
        self.assertEqual(tool.check(self.original, self.returned), (2, 2))
        before = self.returned.read_bytes()
        with patch("sys.stdout", new_callable=io.StringIO) as output:
            self.assertEqual(tool.main([
                "--original", str(self.original), "--returned", str(self.returned)
            ]), 0)
        self.assertIn("2/2", output.getvalue())
        self.assertEqual(before, self.returned.read_bytes())

    def test_placeholder_names_counts_and_malformed_braces_are_refused(self):
        for text in ("{field} {reason}", "{field} {field} {other}",
                     "{field} {field} {reason} {extra}", "{{field}} {reason}",
                     "{field} {field} {reason", "{}"):
            with self.subTest(text=text):
                self.translated[0][3] = text
                self.write(self.returned, self.translated)
                with self.assertRaises(ValueError):
                    tool.check(self.original, self.returned)

    def test_blank_and_partial_sheets(self):
        self.translated[1][3] = "  "
        self.write(self.returned, self.translated)
        with self.assertRaisesRegex(ValueError, "blank"):
            tool.check(self.original, self.returned)
        self.assertEqual(tool.check(self.original, self.returned, True), (1, 2))
        self.write(self.returned, self.rows)
        with self.assertRaisesRegex(ValueError, "no completed"):
            tool.check(self.original, self.returned, True)

    def test_frozen_cells_ids_and_inventory(self):
        for column, text in ((0, "other"), (1, "Changed English"), (2, "{field}")):
            rows = [row.copy() for row in self.translated]
            rows[0][column] = text
            self.write(self.returned, rows)
            with self.subTest(column=column), self.assertRaises(ValueError):
                tool.check(self.original, self.returned)
        for rows in (self.translated[:1], self.translated + self.translated[:1],
                     [*self.translated, ["extra", "Extra", "", "Extra"]]):
            self.write(self.returned, rows)
            with self.assertRaises(ValueError):
                tool.check(self.original, self.returned)

    def test_bad_shape_or_encoding_returns_cli_error(self):
        for content in (b"", b"wrong\theader\n", b"\xff",
                        b"id\tenglish\tplaceholders\ttranslation\n",
                        b'id\tenglish\tplaceholders\ttranslation\n"unterminated',
                        b"id\tenglish\tplaceholders\ttranslation\na\tb\tc\n"):
            self.returned.write_bytes(content)
            with self.subTest(content=content), patch("sys.stderr", new_callable=io.StringIO):
                with self.assertRaises(SystemExit) as error:
                    tool.main(["--original", str(self.original), "--returned", str(self.returned)])
                self.assertEqual(error.exception.code, 1)

    def test_original_must_be_blank_and_bom_is_accepted(self):
        self.write(self.original, self.translated)
        self.write(self.returned, self.translated)
        with self.assertRaisesRegex(ValueError, "blank exported"):
            tool.check(self.original, self.returned)
        self.write(self.original, self.rows)
        self.original.write_bytes(b"\xef\xbb\xbf" + self.original.read_bytes())
        self.assertEqual(tool.check(self.original, self.returned), (2, 2))


if __name__ == "__main__":
    unittest.main()
