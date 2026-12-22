# Provenance: language-selector validation through the translation CLI; our own fixtures (CamCraftLabs#768).
import contextlib
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import docs_i18n


class CliLanguages(unittest.TestCase):
    def arguments(self, command):
        args = [command, '--repo', 'unused', '--ref', 'HEAD', '--path', 'docs', '--memory', 'unused']
        if command in ('plan', 'apply'):
            args += ['--jobs', 'unused']
        if command == 'apply':
            args += ['--model', 'test']
        if command in ('build', 'check'):
            args += ['--out', 'unused']
        return args

    def test_invalid_languages_stop_every_command_before_source_access(self):
        for command in ('status', 'plan', 'apply', 'build', 'check'):
            for lang in ('', ' ', ' de', 'de ', 'de--DE', 'de_', 'de\n', '日本語'):
                with self.subTest(command=command, lang=lang):
                    args = self.arguments(command) + ['--lang', 'de', '--lang', lang]
                    stderr = io.StringIO()
                    with patch.object(docs_i18n, 'Source') as source, contextlib.redirect_stderr(stderr), \
                            self.assertRaises(SystemExit) as result:
                        docs_i18n.main(args)
                    self.assertEqual(result.exception.code, 2)
                    source.assert_not_called()
                    self.assertIn('--lang: language must be ASCII letters', stderr.getvalue())
                    self.assertNotIn('Traceback', stderr.getvalue())

    def test_language_spelling_and_order_are_preserved(self):
        languages = ['de', 'zh-CN', 'pt-BR', 'sr-Latn', 'FR']
        with patch.object(docs_i18n, 'Source'), patch.object(docs_i18n, 'cmd_status', return_value=0) as status:
            args = self.arguments('status')
            for lang in languages:
                args += ['--lang', lang]
            self.assertEqual(docs_i18n.main(args), 0)
            self.assertEqual(status.call_args.args[0].lang, languages)

    def test_process_rejection_leaves_existing_files_untouched(self):
        script = Path(docs_i18n.__file__)
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            sentinel = root / 'existing.json'
            sentinel.write_bytes(b'previous evidence\n')
            for command in ('status', 'plan', 'apply', 'build', 'check'):
                with self.subTest(command=command):
                    result = subprocess.run(
                        [sys.executable, '-I', str(script), *self.arguments(command),
                         '--lang', 'de', '--lang', ''], cwd=root, capture_output=True, text=True)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn('--lang: language must be ASCII letters', result.stderr)
                    self.assertEqual(list(root.iterdir()), [sentinel])
                    self.assertEqual(sentinel.read_bytes(), b'previous evidence\n')
