# Provenance: feedback replacement-file CLI regressions with synthetic translations (CamCraftLabs#768).
import pathlib
import subprocess
import sys

import test_feedback


class FeedbackText(test_feedback.Feedback):
    def test_bad_utf8_names_replacement_and_can_retry(self):
        root = pathlib.Path(self.tmp.name)
        replacement = root / 'whole paragraph.txt'
        self.assertEqual(self.issue(test_feedback.LEAVE, test_feedback.LEAVE)[0], 0)
        script = pathlib.Path(__file__).resolve().parents[1] / 'docs_i18n.py'
        before = {p: p.read_bytes() for p in (root / 'memory').rglob('*') if p.is_file()}

        def run(accept):
            return subprocess.run([
                sys.executable, '-I', str(script), 'feedback', '--repo', self.repo, '--ref', 'HEAD',
                '--path', 'docs', '--glossary', str(root), '--memory', str(root / 'memory'),
                '--issue', str(root / 'issue.json'), '--text', str(replacement), *accept],
                capture_output=True, text=True, check=False)

        for raw in (b'0.4 mm Rohteil \xff', b'x' * 70000 + b'\xc3'):
            for accept in ([], ['--accept']):
                with self.subTest(raw_length=len(raw), accept=accept):
                    replacement.write_bytes(raw)
                    result = run(accept)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(str(replacement) + ': replacement text file is not valid UTF-8', result.stderr)
                    self.assertNotIn('Traceback', result.stderr)
                    self.assertNotIn('new      ', result.stdout)
                    self.assertEqual(replacement.read_bytes(), raw)
                    self.assertEqual({p: p.read_bytes() for p in (root / 'memory').rglob('*') if p.is_file()}, before)

        text = '0.4 mm vom Rohteil stehen lassen.'
        replacement.write_text(text + '\n', encoding='utf-8')
        result = run([])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('new      ' + text, result.stdout)
        self.assertEqual({p: p.read_bytes() for p in (root / 'memory').rglob('*') if p.is_file()}, before)
        result = run(['--accept'])
        self.assertEqual(result.returncode, 0, result.stderr)
        record = self.record('Leave 0.4 mm of stock.')
        self.assertEqual((record['text'], record['reviewed']), (text, 'yes'))
        self.assertEqual(replacement.read_text(encoding='utf-8'), text + '\n')


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromName('test_bad_utf8_names_replacement_and_can_retry', FeedbackText)
