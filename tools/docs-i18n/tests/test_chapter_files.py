# Provenance: chapter file validation regression tests; our own fixtures (CamCraftLabs#768).
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import mdbook


class ChapterFiles(unittest.TestCase):
    def test_directory_is_not_a_chapter(self):
        with tempfile.TemporaryDirectory() as folder:
            chapter = Path(folder) / 'chapter.md'
            chapter.mkdir()
            menu = '- [Chapter](chapter.md)\n'
            self.assertEqual(mdbook.not_there(menu, folder), ['chapter.md'])
            chapter.rmdir()
            chapter.write_text('# Chapter\n', encoding='utf-8')
            self.assertEqual(mdbook.not_there(menu, folder), [])

    def test_nested_encoded_paths_and_missing_files(self):
        with tempfile.TemporaryDirectory() as folder:
            guide = Path(folder) / 'guide'
            guide.mkdir()
            (guide / 'first page.md').write_text('# First\n', encoding='utf-8')
            (guide / 'directory.md').mkdir()
            menu = ('- [First](guide/first%20page.md)\n'
                    '- [Directory](guide/directory.md)\n'
                    '- [Missing](guide/missing.md)\n- [Draft]()\n')
            self.assertEqual(mdbook.not_there(menu, folder),
                             ['guide/directory.md', 'guide/missing.md'])

    def test_a_generated_chapter_is_skipped(self):
        with tempfile.TemporaryDirectory() as folder:
            menu = '- [Chapter](chapter.md)\n- [Generated](reference/commands.md)\n'
            self.assertEqual(mdbook.not_there(menu, folder, frozenset({'reference/commands.md'})), ['chapter.md'])
            self.assertEqual(mdbook.not_there(menu, folder), ['chapter.md', 'reference/commands.md'])

    def test_symlink_must_resolve_to_a_file(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'file.md').write_text('# File\n', encoding='utf-8')
            (root / 'directory').mkdir()
            for name, target in [('good.md', 'file.md'), ('bad.md', 'directory'),
                                 ('dangling.md', 'missing.md')]:
                os.symlink(target, root / name)
            menu = '- [Good](good.md)\n- [Bad](bad.md)\n- [Dangling](dangling.md)\n'
            self.assertEqual(mdbook.not_there(menu, folder), ['bad.md', 'dangling.md'])
