# Provenance: tests of termbase_gap_fill.py on made-up termbase rows, and of the committed gap-fill cells against their review options (CamCraftLabs#593); our own code.
import contextlib
import io
import os
import tempfile
import unittest

import termbase_gap_fill as gap

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'glossary')
HEAD = 'rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote'
VERB = 'verb form; the feature needs the noun'


def write(path, *lines):
    with open(path, 'w', encoding='utf-8') as fh:
        fh.write('\n'.join(lines) + '\n')


def read(path):
    with open(path, encoding='utf-8') as fh:
        return fh.read()


class GapFill(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = tmp.name
        for lg in gap.LANGS:
            write(self.path(lg + '.tsv'), '# provenance: made-up rows.', HEAD,
                  '1\tlead\tmove\t%s\t\t\tneeds book source\tempty' % lg,
                  '2\tcountersink\thole\t%s\t\t\tneeds book source\tempty' % lg,
                  '3\tslot\tgroove\t%s\tkept\tIATE 9\thigh\t' % lg)
        write(self.path('ro-review.tsv'), '# provenance: made-up rows.', 'term', 'lead')
        write(self.path('reviewed-entries.tsv'), '# provenance: made-up rows.', 'slot\tI1', gap.GAP_MARK,
              'lead\tI2\tmedium,note=thread lead only', 'countersink\tI3\tonly=sv',
              'countersink\tI3\tonly=de,low,note=' + VERB)
        rows = ['%s\t6821 x\t%s\tnative%s\t3\tfullForm' % (sid, lg, sid[-1])
                for sid in ('IATE-2', 'IATE-3') for lg in gap.LANGS]
        write(self.path('iate.tsv'), 'iate_id\tdomain\tlang\tterm\treliability\tterm_type', *rows)
        write(self.path('termium.tsv'), 'termium_id\tdomain\tlang\tterm\treliability')

    def path(self, name):
        return os.path.join(self.dir, name)

    def fill(self):
        with contextlib.redirect_stdout(io.StringIO()):
            gap.main([self.dir, self.path('iate.tsv'), self.path('termium.tsv')])
        return {lg: read(self.path(lg + '.tsv')) for lg in gap.LANGS}

    def test_a_second_run_changes_nothing(self):
        first = self.fill()
        for lg, text in first.items():
            self.assertEqual(text.splitlines()[0].count(gap.PROV_NOTE), 1, lg)
        self.assertEqual(self.fill(), first)

    def test_options_set_the_language_the_confidence_and_the_note(self):
        out = self.fill()
        self.assertIn('\tde\tnative2\tIATE 2\tmedium\tthread lead only\n', out['de'])
        self.assertIn('\tde\tnative3\tIATE 3\tlow\t' + VERB + '\n', out['de'])
        self.assertIn('\tsv\tnative3\tIATE 3\thigh\t\n', out['sv'])
        self.assertIn('2\tcountersink\thole\tfr\t\t\tneeds book source\tempty\n', out['fr'])

    def test_filled_and_reviewed_cells_stay(self):
        out = self.fill()
        for lg, text in out.items():
            self.assertIn('\t%s\tkept\tIATE 9\thigh\t\n' % lg, text)
        self.assertIn('1\tlead\tmove\tro\t\t\tneeds book source\tempty\n', out['ro'])


class CommittedCells(unittest.TestCase):
    def test_the_provenance_sentence_is_there_once(self):
        for lg in gap.LANGS:
            line = read(os.path.join(ROOT, lg + '.tsv')).splitlines()[0]
            self.assertEqual(line.lower().count('gap fill 2026-12-18'), 1, lg)

    def test_cells_keep_the_cap_and_the_note_of_their_entry(self):
        seen = 0
        cells = {lg: {(r['term'], r['source']): r for r in gap.read_tsv(os.path.join(ROOT, lg + '.tsv'))[2]}
                 for lg in gap.LANGS}
        for term, sid, opts in gap.load_decisions(os.path.join(ROOT, 'reviewed-entries.tsv')):
            source = ('IATE ' if sid[0] == 'I' else 'TERMIUM ') + sid[1:]
            for lg in gap.LANGS:
                cell = cells[lg].get((term, source))
                if cell is None or lg in opts['drop'] or (opts['only'] is not None and lg not in opts['only']):
                    continue
                seen += 1
                where = '%s %s %s' % (lg, term, source)
                if opts['cap']:
                    self.assertLessEqual(gap.RANK[cell['confidence']], gap.RANK[opts['cap']], where)
                self.assertTrue(cell['note'].startswith(opts['note']), where)
                if opts['note']:
                    self.assertNotEqual(cell['confidence'], 'high', where)
                if lg in opts['pick']:
                    self.assertEqual(cell['native_term'], opts['pick'][lg], where)
        self.assertEqual(seen, 219)


if __name__ == '__main__':
    unittest.main()
