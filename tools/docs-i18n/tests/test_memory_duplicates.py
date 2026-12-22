# Provenance: ambiguous translation-memory JSON regression tests; our own fixtures (CamCraftLabs#768).
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from memory import Memory, key  # noqa: E402


class DuplicateMemoryFields(unittest.TestCase):
    def test_duplicate_fields_are_refused_without_changing_input(self):
        record = dict(hash=key('Stock'), source='Stock', text='Rohteil', model='test',
                      date='2026-12-20', reviewed='no', other_sense=[])
        for field in record:
            for escaped in (False, True):
                with self.subTest(field=field, escaped=escaped), tempfile.TemporaryDirectory() as folder:
                    os.mkdir(os.path.join(folder, 'de'))
                    path = os.path.join(folder, 'de', 'page.jsonl')
                    name = ('"\\u%04x%s"' % (ord(field[0]), field[1:])) if escaped else json.dumps(field)
                    # Conflicting review state or translation must never silently choose the last field.
                    value = 'yes' if field == 'reviewed' else record[field]
                    bad = json.dumps(record)[:-1] + ', ' + name + ': ' + json.dumps(value) + '}\n'
                    original = json.dumps(record) + '\n' + bad
                    with open(path, 'w', encoding='utf-8') as fh:
                        fh.write(original)
                    with self.assertRaisesRegex(ValueError, 'page.jsonl line 2: duplicate memory field: ' + repr(field)):
                        Memory(folder, 'de')
                    with open(path, encoding='utf-8') as fh:
                        self.assertEqual(fh.read(), original)

    def test_valid_memory_round_trips_with_unicode_and_review_state(self):
        with tempfile.TemporaryDirectory() as folder:
            memory = Memory(folder, 'de')
            memory.put('page', 'Stock', 'Rohteil – prüfen', 'test', '2026-12-20', [])
            memory.records[key('Stock')]['reviewed'] = 'yes'
            memory.save([key('Stock')])
            self.assertEqual(Memory(folder, 'de').get('Stock'), memory.get('Stock'))
