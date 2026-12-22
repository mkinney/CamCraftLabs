# Provenance: committed pending catalogue path regression using our own fixtures (CamCraftLabs#768).
from pathlib import Path
import json
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from pages import Source


class SourcePaths(unittest.TestCase):
    def test_pending_names_are_read_without_quoting_or_line_splitting(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)

            def git(*args):
                return subprocess.run(['git', '-C', folder, *args], check=True,
                                      capture_output=True)

            git('init', '-q')
            git('config', 'core.quotepath', 'true')
            expected = {'ui.coffee': 'Kaffee', 'ui.quote': 'Zitat',
                        'ui.line': 'Zeile', 'ui.guide': 'Anleitung'}
            for name, (key, text) in zip(
                    ['café.json', 'a"quote.json', 'line\nbreak.json', '日本語.json'],
                    expected.items()):
                path = root / 'assets/locales/pending' / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(json.dumps({'de': {key: text}}), encoding='utf-8')
            git('add', 'assets')
            git('-c', 'user.name=Test', '-c', 'user.email=test@example.invalid',
                'commit', '-qm', 'Own source fixtures')
            source = Source(folder, 'HEAD', 'docs')
            self.assertEqual(source._solidcraft('de'), expected)
