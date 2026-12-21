# Provenance: CLI translator-attribution validation and memory preservation regressions; our own fixtures (CamCraftLabs#768).
import os
import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline
from memory import Memory


class ModelProvenance(test_pipeline.Pipeline):
    def prepare(self):
        memory = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        memory.put('a', 'Existing source', 'Vorhandener Text', 'previous model', '2026-12-20', [])
        memory.save([])
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        root = Path(self.tmp.name)
        paths = [*root.glob('memory/de/*.jsonl'), *root.glob('jobs/de/*.json')]
        return {path: path.read_bytes() for path in paths}

    def test_invalid_model_is_refused_before_any_input_access(self):
        for model in ('', ' ', '\t\r\n', '\u00a0\u2003', '\ud800', '\udfff', 'model\udcff'):
            for dry_run in ([], ['--dry-run']):
                with self.subTest(model=repr(model), dry_run=dry_run):
                    code, out = self.run_tool('apply', '--model', model, '--repo', '/missing-source', *dry_run)
                    self.assertEqual(code, 2, out)
                    self.assertIn('--model must name the translator using nonblank UTF-8 text', out)
                    self.assertNotIn('git ', out)
                    self.assertNotIn('Traceback', out)
                    self.assertFalse(Path(self.tmp.name, 'memory').exists())

    def test_invalid_model_preserves_existing_memory_and_answers(self):
        before = self.prepare()
        for model in ('', ' \t', 'model\udcff'):
            with self.subTest(model=repr(model)):
                code, out = self.run_tool('apply', '--model', model)
                self.assertEqual(code, 2, out)
                self.assertIn('--model must name the translator', out)
                self.assertEqual({path: path.read_bytes() for path in before}, before)
                paths = set(Path(self.tmp.name).glob('memory/de/*'))
                self.assertEqual(paths, {p for p in before if p.suffix == '.jsonl'})

    @unittest.skipUnless(os.name == 'posix', 'POSIX byte arguments')
    def test_non_utf8_process_argument_preserves_memory(self):
        before = self.prepare()
        script = Path(__file__).resolve().parents[1] / 'docs_i18n.py'
        args = [sys.executable, '-I', str(script), 'apply', '--repo', self.repo, '--ref', 'HEAD',
                '--path', 'docs', '--lang', 'de', '--glossary', self.tmp.name,
                '--memory', str(Path(self.tmp.name, 'memory')), '--jobs', str(Path(self.tmp.name, 'jobs')),
                '--model']
        result = subprocess.run([*map(os.fsencode, args), b'model\xff'], capture_output=True)
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertEqual({path: path.read_bytes() for path in before}, before)
        self.assertIn(b'--model must name the translator', result.stderr)
        self.assertNotIn(b'Traceback', result.stderr)

    def test_valid_unicode_model_round_trips_without_normalization(self):
        self.prepare()
        model = ' Traducteur 日本語 🛠 / version 2 '
        code, out = self.run_tool('apply', '--model', model)
        self.assertEqual(code, 0, out)
        memory = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        self.assertEqual(memory.get('Existing source')['model'], 'previous model')
        translated = [r for r in memory.records.values() if r['source'] != 'Existing source']
        self.assertTrue(translated)
        self.assertTrue(all(r['model'] == model and r['reviewed'] == 'no' for r in translated))


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames([
        'test_invalid_model_is_refused_before_any_input_access',
        'test_invalid_model_preserves_existing_memory_and_answers',
        'test_non_utf8_process_argument_preserves_memory',
        'test_valid_unicode_model_round_trips_without_normalization',
    ], ModelProvenance)
