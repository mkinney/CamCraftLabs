# Provenance: translation-memory diagnostics for malformed JSON field names; our own fixtures (CamCraftLabs#768).
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline


class MemoryFieldDiagnostics(test_pipeline.Pipeline):
    def test_duplicate_field_diagnostic_is_utf8_and_preserves_memory(self):
        self.assertEqual(self.translate()[1][0], 0)
        folder = os.path.join(self.tmp.name, 'memory', 'de')
        name = sorted(os.listdir(folder))[0]
        path = os.path.join(folder, name)
        with open(path, encoding='utf-8') as fh:
            original = fh.read()
        for field in ('\ud800', '\udfff', '\nforged diagnostic', '\x1b[2J'):
            with self.subTest(field=repr(field)):
                key = json.dumps(field)
                content = '{' + key + ': 1, ' + key + ': 2}\n'
                with open(path, 'w', encoding='utf-8') as fh:
                    fh.write(content)
                code, out = self.run_tool('status')
                self.assertEqual(code, 2, repr(out))
                self.assertIn('duplicate memory field: ' + repr(field), out)
                out.encode('utf-8')
                self.assertNotIn('Traceback', out)
                with open(path, encoding='utf-8') as fh:
                    self.assertEqual(fh.read(), content)
        with open(path, 'w', encoding='utf-8') as fh:
            fh.write(original)
        self.assertEqual(self.run_tool('status')[0], 0)


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromName(
        'test_duplicate_field_diagnostic_is_utf8_and_preserves_memory', MemoryFieldDiagnostics)
