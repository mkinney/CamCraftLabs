# Provenance: committed source encoding diagnostics through the CLI; our own synthetic Git fixtures (#768).
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(__file__).resolve().parents[1] / 'docs_i18n.py'


class SourceEncoding(unittest.TestCase):
    def test_named_committed_inputs_and_repaired_retry(self):
        for name in ('docs/page.md', 'assets/i18n/zh-CN.toml'):
            for offset in (0, 24000):
                with self.subTest(name=name, offset=offset), tempfile.TemporaryDirectory() as folder:
                    root = Path(folder)
                    repo = root / 'repo'
                    repo.mkdir()

                    def git(*args):
                        return subprocess.run(['git', '-C', str(repo), *args], check=True,
                                              capture_output=True).stdout.decode().strip()

                    git('init', '-q')
                    git('config', 'user.name', 'Fixture')
                    git('config', 'user.email', 'fixture@example.invalid')
                    page = repo / 'docs/page.md'
                    catalog = repo / 'assets/i18n/zh-CN.toml'
                    page.parent.mkdir(parents=True)
                    catalog.parent.mkdir(parents=True)
                    page.write_text('# Heading\n\nText.\n', encoding='utf-8')
                    catalog.write_text('', encoding='utf-8')
                    broken = repo / name
                    good = broken.read_bytes()
                    broken.write_bytes(b' ' * offset + b'\xff')
                    git('add', '.')
                    git('commit', '-qm', 'synthetic invalid input')
                    commit = git('rev-parse', 'HEAD')
                    # Working files are valid: only the pinned commit must be read.
                    broken.write_bytes(good)
                    args = [sys.executable, '-I', str(TOOL), 'status', '--repo', str(repo),
                            '--ref', commit, '--path', 'docs', '--lang', 'de',
                            '--memory', str(root / 'memory')]
                    result = subprocess.run(args, capture_output=True, text=True)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(commit + ':' + name, result.stderr)
                    self.assertIn('not valid UTF-8', result.stderr)
                    self.assertNotIn('Traceback', result.stderr)
                    self.assertNotIn('segments to translate', result.stdout)
                    if name.endswith('.md'):
                        self.assertEqual(result.stdout, '')
                    self.assertFalse((root / 'memory').exists())
                    self.assertEqual(broken.read_bytes(), good)
                    git('add', '.')
                    git('commit', '-qm', 'repair encoding')
                    args[args.index('--ref') + 1] = 'HEAD'
                    retry = subprocess.run(args, capture_output=True, text=True)
                    self.assertEqual(retry.returncode, 0, retry.stderr)
                    self.assertIn('1 pages', retry.stdout)
