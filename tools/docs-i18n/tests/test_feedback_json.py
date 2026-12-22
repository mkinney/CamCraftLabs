# Provenance: ambiguous feedback JSON regressions using synthetic issue data (CamCraftLabs#768).
import json
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import feedback  # noqa: E402


class FeedbackJson(unittest.TestCase):
    def test_duplicate_fields_are_refused_even_when_values_match(self):
        body = '\n\n'.join('### %s\n\nvalue' % label for label in feedback.FIELDS.values())
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / 'issue.json'
            for field, value in [('number', '1'), ('body', json.dumps(body))]:
                for second in [value, '2' if field == 'number' else '"other body"']:
                    with self.subTest(field=field, second=second):
                        raw = json.dumps({'number': 1, 'body': body})
                        path.write_text(raw[:-1] + ', ' + json.dumps(field) + ': ' + second + '}', encoding='utf-8')
                        before = path.read_bytes()
                        with self.assertRaisesRegex(ValueError, 'duplicate feedback field'):
                            feedback.read_issue(str(path))
                        self.assertEqual(path.read_bytes(), before)

    def test_unambiguous_issue_still_loads(self):
        body = '\n\n'.join('### %s\n\nvalue' % label for label in feedback.FIELDS.values())
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / 'issue.json'
            path.write_text(json.dumps({'number': 1, 'body': body}), encoding='utf-8')
            number, fields = feedback.read_issue(str(path))
            self.assertEqual(number, '1')
            self.assertEqual(fields, dict.fromkeys(feedback.FIELDS, 'value'))
