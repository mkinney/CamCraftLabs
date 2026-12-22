# Provenance: feedback input diagnostics against synthetic issue exports (CamCraftLabs#768).
import pathlib
import subprocess
import sys

import test_pipeline


class FeedbackEncoding(test_pipeline.Pipeline):
    def test_invalid_exports_name_the_file_and_preserve_memory(self):
        root = pathlib.Path(self.tmp.name)
        issue = root / 'broken-issue.json'
        memory = root / 'memory'
        memory.mkdir()
        sentinel = memory / 'keep.txt'
        sentinel.write_bytes(b'keep existing memory\n')
        script = pathlib.Path(__file__).resolve().parents[1] / 'docs_i18n.py'
        cases = [(b'{\n "number": 900,\n "body": }', 'invalid feedback JSON at line 3 column 10'),
                 (b'{"number": 900, "body": "\xff"}', 'feedback file is not valid UTF-8')]
        for raw, diagnostic in cases:
            for accept in ([], ['--accept']):
                with self.subTest(raw=raw, accept=accept):
                    issue.write_bytes(raw)
                    result = subprocess.run([
                        sys.executable, str(script), 'feedback', '--repo', self.repo, '--ref', 'HEAD',
                        '--path', 'docs', '--glossary', str(root), '--memory', str(memory),
                        '--issue', str(issue), *accept], capture_output=True, text=True, check=False)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(str(issue) + ': ' + diagnostic, result.stderr)
                    self.assertNotIn('Traceback', result.stderr)
                    self.assertEqual(result.stdout, '')
                    self.assertEqual(issue.read_bytes(), raw)
                    self.assertEqual(list(memory.rglob('*')), [sentinel])
                    self.assertEqual(sentinel.read_bytes(), b'keep existing memory\n')
