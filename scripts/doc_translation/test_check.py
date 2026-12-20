# Provenance: synthetic Markdown examples for the CamCraftLabs#768 invariant checker.
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import check


class CheckTests(unittest.TestCase):
    def test_translated_prose(self):
        self.assertEqual([], check.check(
            '# Drill 10mm\nUse `mold check` and [help](guide.md).\n',
            '# Bohren 10mm\nMit `mold check` und [Hilfe](guide.md).\n'))

    def test_each_protected_class(self):
        pairs = [
            ('```gcode\nG1 X10\n```\n', '```gcode\nG1 X11\n```\n', 'code blocks'),
            ('Use `mold check`.', 'Use `mold make`.', 'inline code'),
            ('[Help](guide.md)', '[Hilfe](other.md)', 'links'),
            ('10mm', '11mm', 'numbers'),
            ('1.25 mm', '1,25 mm', 'numbers'),
            ('5%', '5', 'numbers'),
            ('[10 holes](guide.md)', '[11 holes](guide.md)', 'numbers'),
        ]
        for source, target, category in pairs:
            with self.subTest(category=category, source=source):
                self.assertIn(category, check.check(source, target))

    def test_duplicates_not_sets(self):
        for text in ('10 ', '`command` ', '[help](guide.md) '):
            self.assertTrue(check.check(text * 2, text))

    def test_fences_and_newlines_preserved(self):
        text = '~~~text\n```\n~~~\n'
        self.assertEqual([], check.check(text, text))
        self.assertIn('code blocks', check.check(text, text.replace('\n', '\r\n')))

    def test_unsupported_not_passed(self):
        for text in ('```\nunclosed', '`unclosed', '    code', '<div>x</div>',
                     '{{ template }}', '[x](bad url', '[x][ref]', '[shortcut]',
                     '[x](a(b(c)))', r'escaped \* text'):
            with self.subTest(text=text), self.assertRaises(ValueError):
                check.check(text, text)

    def test_images(self):
        self.assertEqual([], check.check("![Part](part.png)", "![Teil](part.png)"))
        self.assertIn("links", check.check("![Part](part.png)", "![Teil](other.png)"))

    def test_autolinks(self):
        self.assertIn('links', check.check('<https://example.org/a>', '<https://example.org/b>'))

    def test_cli_status_and_no_mutation(self):
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / 'en.md'
            target = Path(directory) / 'de.md'
            source.write_text('Use `command` at 10 mm.\n')
            for content, status in [('Mit `command` bei 10 mm.\n', 0),
                                    ('Mit `other` bei 10 mm.\n', 1),
                                    ('```\n', 2)]:
                target.write_text(content)
                result = subprocess.run([sys.executable, '-I', str(Path(check.__file__)),
                                         str(source), str(target)], capture_output=True)
                self.assertEqual(status, result.returncode, result.stderr)
                self.assertEqual(content, target.read_text())
            self.assertEqual('Use `command` at 10 mm.\n', source.read_text())


if __name__ == '__main__':
    unittest.main()
