# Provenance: CLI regressions for deeply nested translation input JSON; our own fixtures (CamCraftLabs#768).
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline


class NestedInputs(test_pipeline.Pipeline):
    def invoke(self, command, *extra):
        root = Path(self.tmp.name)
        args = [sys.executable, '-I', str(Path(test_pipeline.docs_i18n.__file__)), command,
                '--repo', self.repo, '--ref', 'HEAD', '--path', 'docs', '--lang', 'de',
                '--memory', str(root / 'memory')]
        if command in ('plan', 'apply', 'check'):
            args += ['--glossary', str(root)]
        if command in ('plan', 'apply'):
            args += ['--jobs', str(root / 'jobs')]
        if command in ('build', 'check'):
            args += ['--out', str(root / 'out')]
        return subprocess.run(args + list(extra), capture_output=True, text=True, encoding='utf-8')

    def snapshot(self, name):
        root = Path(self.tmp.name) / name
        return {str(p.relative_to(root)): p.read_bytes() for p in root.rglob('*') if p.is_file()}

    def nested(self):
        # CPython 3.14's C decoder permits much deeper input than the Python recursion limit.
        for opening, closing in (('[', ']'), ('{"value":', '}')):
            for ending in (closing * 200000, ''):
                yield (opening * 200000 + 'null' + ending).encode('utf-8')

    def test_memory_nesting_names_line_and_all_commands_preserve_files(self):
        self.assertEqual(self.translate()[1][0], 0)
        self.assertEqual(self.run_tool('build')[0], 0)
        root = Path(self.tmp.name)
        path = sorted((root / 'memory' / 'de').glob('*.jsonl'))[0]
        original = path.read_bytes()
        outputs = self.snapshot('out')
        jobs = self.snapshot('jobs')
        for nested in self.nested():
            path.write_bytes(original.splitlines(keepends=True)[0] + nested + b'\n')
            before = self.snapshot('memory')
            for command in ('status', 'plan', 'apply', 'build', 'check'):
                with self.subTest(command=command, prefix=nested[:20]):
                    result = self.invoke(command, *(['--model', 'test'] if command == 'apply' else []))
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(path.name + ' line 2: memory JSON is nested too deeply', result.stderr)
                    self.assertNotIn('Traceback', result.stderr)
                    self.assertEqual(self.snapshot('memory'), before)
                    self.assertEqual(self.snapshot('jobs'), jobs)
                    self.assertEqual(self.snapshot('out'), outputs)
        path.write_bytes(original)
        self.assertEqual(self.invoke('status').returncode, 0)
        self.assertEqual(self.invoke('check').returncode, 0)

    def test_answer_nesting_preserves_earlier_answers_and_existing_memory(self):
        memory = test_pipeline.Memory(str(Path(self.tmp.name) / 'memory'), 'de')
        memory.put('other', 'Other text', 'Anderer Text', 'test', '2026-12-22', [])
        memory.save([])
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        path = Path(self.tmp.name) / 'jobs' / 'de' / '02.answer.json'
        before = self.snapshot('memory')
        for nested in self.nested():
            path.write_bytes(nested)
            answers = self.snapshot('jobs')
            for mode in ([], ['--dry-run']):
                with self.subTest(mode=mode, prefix=nested[:20]):
                    result = self.invoke('apply', '--model', 'test', *mode)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(str(path) + ': answer JSON is nested too deeply', result.stderr)
                    self.assertNotIn('Traceback', result.stderr)
                    self.assertEqual(self.snapshot('memory'), before)
                    self.assertEqual(self.snapshot('jobs'), answers)
        path.write_text('[]', encoding='utf-8')
        result = self.invoke('apply', '--model', 'test')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.run_tool('build')[0], 0)
        self.assertEqual(self.run_tool('check')[0], 0)


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames([
        'test_memory_nesting_names_line_and_all_commands_preserve_files',
        'test_answer_nesting_preserves_earlier_answers_and_existing_memory'], NestedInputs)
