# Provenance: regression tests of the local two-page CLI using our synthetic Markdown (CamCraftLabs#768).
import pathlib
import subprocess
import sys
import tempfile
import unittest

CLI = pathlib.Path(__file__).resolve().parents[1] / 'docs_i18n.py'


class PairCli(unittest.TestCase):
    def run_pair(self, source, target, expected):
        with tempfile.TemporaryDirectory() as folder:
            a, b = pathlib.Path(folder) / 'en.md', pathlib.Path(folder) / 'de.md'
            a.write_bytes(source.encode())
            if target is not None:
                b.write_bytes(target.encode())
            result = subprocess.run([sys.executable, '-I', str(CLI), 'check-pair', str(a), str(b)],
                                    capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
            self.assertEqual(a.read_bytes(), source.encode())
            if target is not None:
                self.assertEqual(b.read_bytes(), target.encode())

    def test_local_translation(self):
        self.run_pair('# Feed\r\n\r\nUse `G1` at 10 mm.\r\n',
                      '# Vorschub\r\n\r\nNutze `G1` bei 10 mm.\r\n', 0)

    def test_reported_changes(self):
        source = '# Feed\n\nUse `G1` at 10 mm in settings.toml.\n\n- Stop.\n'
        for target in [source.replace('mm', 'cm'), source.replace('G1', 'G0'),
                       source.replace('settings.toml', 'config.toml'),
                       '<!--\n' + source + '-->\n', source.replace('- Stop.\n', '')]:
            with self.subTest(target=target):
                self.run_pair(source, target, 1)

    def test_read_error(self):
        self.run_pair('Hello.\n', None, 2)

    def test_unsupported_syntax(self):
        self.run_pair('---\ntitle: Feed\n---\n', '---\ntitle: Feed\n---\n', 2)

    def test_invalid_utf8(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / 'bad.md'
            path.write_bytes(b'\xff')
            result = subprocess.run([sys.executable, '-I', str(CLI), 'check-pair', str(path), str(path)],
                                    capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertNotIn('Traceback', result.stderr)


if __name__ == '__main__':
    unittest.main()
