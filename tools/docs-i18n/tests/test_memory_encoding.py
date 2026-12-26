# Provenance: CLI recovery for invalid UTF-8 translation memory; our own synthetic files (CamCraftLabs#768).
import os
from pathlib import Path
import subprocess
import sys
import unittest

import test_pipeline


class MemoryEncoding(unittest.TestCase):
    def setUp(self):
        self.fixture = test_pipeline.Pipeline()
        self.addCleanup(self.fixture.doCleanups)
        self.fixture.setUp()
        self.tmp, self.repo = self.fixture.tmp, self.fixture.repo

    def test_bad_encoding_names_file_before_writing(self):
        memory = Path(self.tmp.name, 'memory', 'de')
        memory.mkdir(parents=True)
        broken = memory / 'broken.jsonl'
        # Exercise decoding at the start and beyond the first text-buffer read.
        for prefix in (b'', b' ' * 20000):
            with self.subTest(prefix_length=len(prefix)):
                content = prefix + b'\xff\n'
                broken.write_bytes(content)
                for command in ('status', 'plan', 'build', 'check', 'apply'):
                    with self.subTest(command=command):
                        args = [sys.executable, str(Path(__file__).resolve().parents[1] / 'docs_i18n.py'),
                                command, '--repo', self.repo, '--ref', 'HEAD', '--path', 'docs', '--lang', 'de',
                                '--memory', str(memory.parent)]
                        if command in ('plan', 'apply', 'check'):
                            args += ['--glossary', self.tmp.name]
                        if command in ('plan', 'apply'):
                            args += ['--jobs', os.path.join(self.tmp.name, 'jobs')]
                        if command in ('build', 'check'):
                            args += ['--out', os.path.join(self.tmp.name, 'out')]
                        if command == 'apply':
                            args += ['--model', 'test']
                        result = subprocess.run(args, capture_output=True, text=True, check=False)
                        self.assertEqual(result.returncode, 2, result.stderr)
                        self.assertIn(str(broken), result.stderr)
                        self.assertIn('not valid UTF-8', result.stderr)
                        self.assertNotIn('Traceback', result.stderr)
                        # At the start of a line only: the commit in "docs at <commit>:" can end in "de".
                        self.assertNotRegex(result.stdout, r'(?m)^de:')
                        self.assertEqual(broken.read_bytes(), content)
                        self.assertFalse(Path(self.tmp.name, 'jobs').exists())
                        self.assertFalse(Path(self.tmp.name, 'out').exists())
        broken.write_bytes(b'')
        code, output = self.fixture.run_tool('status')
        self.assertEqual(code, 0, output)
