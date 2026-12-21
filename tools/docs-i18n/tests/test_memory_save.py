# Provenance: translation-memory save failure regressions; synthetic fixtures (CamCraftLabs#768).
import os
import pathlib
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from memory import Memory, key


class MemorySave(unittest.TestCase):
    def seed(self, folder):
        memory = Memory(folder, 'de')
        memory.put('page', 'Feed.', 'Vorschub.', 'test', '2026-12-20', [])
        memory.save([key('Feed.')])
        return memory, pathlib.Path(folder) / 'de' / 'page.jsonl'

    def test_failed_save_preserves_original_and_removes_temporary_file(self):
        for failure in ('encoding', 'fsync', 'replace'):
            with self.subTest(failure=failure), tempfile.TemporaryDirectory() as folder:
                memory, path = self.seed(folder)
                original = path.read_bytes()
                memory.records[key('Feed.')]['text'] = 'Neu.'
                if failure == 'encoding':
                    memory.records[key('Feed.')]['text'] = '\ud800'
                    with self.assertRaises(UnicodeEncodeError):
                        memory.save([])
                else:
                    with patch('memory.os.' + failure, side_effect=OSError('injected save failure')):
                        with self.assertRaisesRegex(OSError, 'injected save failure'):
                            memory.save([])
                self.assertEqual(path.read_bytes(), original)
                self.assertEqual(list(path.parent.iterdir()), [path])
                self.assertEqual(Memory(folder, 'de').get('Feed.')['text'], 'Vorschub.')

    def test_success_replaces_complete_file_preserves_mode_and_skips_unchanged(self):
        with tempfile.TemporaryDirectory() as folder:
            memory, path = self.seed(folder)
            path.chmod(0o640)
            mode = path.stat().st_mode  # Windows keeps only the read-only flag of a chmod
            memory.review(key('Feed.'), 'Vorschub – geprüft.', 'reviewer', '2026-12-20', [])
            memory.put('page', 'Stock.', 'Rohteil.', 'test', '2026-12-20', [])
            real_replace = os.replace

            def inspect_complete_file(source, destination):
                self.assertEqual(pathlib.Path(source).parent, path.parent)
                self.assertEqual(pathlib.Path(source).read_text(encoding='utf-8').count('\n'), 2)
                self.assertEqual(Memory(folder, 'de').get('Feed.')['text'], 'Vorschub.')
                real_replace(source, destination)

            with patch('memory.os.replace', side_effect=inspect_complete_file) as replace:
                memory.save([key('Stock.'), key('Feed.')])
                replace.assert_called_once()
            self.assertEqual(path.stat().st_mode, mode)
            self.assertEqual(Memory(folder, 'de').records, memory.records)
            before = path.stat().st_mtime_ns
            with patch('memory.os.replace', side_effect=AssertionError('unchanged file replaced')):
                memory.save([key('Stock.'), key('Feed.')])
            self.assertEqual(path.stat().st_mtime_ns, before)
            self.assertEqual(list(path.parent.iterdir()), [path])


if __name__ == '__main__':
    unittest.main()
