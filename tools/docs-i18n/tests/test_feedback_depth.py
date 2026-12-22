# Provenance: feedback JSON nesting CLI regression using our own synthetic issue exports (CamCraftLabs#768).
import pathlib
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import test_feedback


class FeedbackDepth(test_feedback.Feedback):
    def test_deep_feedback_names_input_and_preserves_memory(self):
        path = pathlib.Path(self.tmp.name) / 'deep feedback.json'
        cli = pathlib.Path(__file__).resolve().parents[1] / 'docs_i18n.py'
        memory = pathlib.Path(self.tmp.name) / 'memory'
        before = {p.relative_to(memory): p.read_bytes() for p in memory.rglob('*') if p.is_file()}
        for opening, closing in [('[', ']'), ('{"extra":', '}')]:
            for accept in [[], ['--accept']]:
                with self.subTest(opening=opening, accept=accept):
                    raw = (opening * 200000 + '0' + closing * 200000).encode()
                    path.write_bytes(raw)
                    args = [sys.executable, '-I', str(cli), 'feedback', '--repo', self.repo,
                            '--ref', 'HEAD', '--path', 'docs', '--glossary', self.tmp.name,
                            '--memory', str(memory), '--issue', str(path), *accept]
                    result = subprocess.run(args, capture_output=True, text=True, timeout=30)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(str(path) + ': feedback JSON nesting exceeds the parser limit', result.stderr)
                    self.assertNotIn('Traceback', result.stderr)
                    self.assertEqual(result.stdout, '')
                    self.assertEqual(path.read_bytes(), raw)
                    self.assertEqual({p.relative_to(memory): p.read_bytes()
                                      for p in memory.rglob('*') if p.is_file()}, before)
        self.assertEqual(self.issue(test_feedback.LEAVE, test_feedback.LEAVE)[0], 0)


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames(['test_deep_feedback_names_input_and_preserves_memory'], FeedbackDepth)
