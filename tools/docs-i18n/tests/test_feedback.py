# Provenance: tests of the way back of a "Suggest a change" issue into the memory; our own text (CamCraftLabs#768).
import contextlib
import io
import json
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline  # noqa: E402  (its folder is on the path now; it adds the folder of the tool)
import feedback  # noqa: E402
from additions import BANNER  # noqa: E402
from memory import Memory, key  # noqa: E402

FORM = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '.github', 'ISSUE_TEMPLATE',
                    'docs-feedback.yml')
PAGE = ('# Place the stock\n\nOpen **File** and set `G54`, see [the part](#place-the-stock).\n\n- Leave 0.4 mm of stock.\n'
        '- Open it.\n- Open this.\n\nSee **Place the stock**.\n')
MEMORY = [('Place the stock', 'Rohteil platzieren'),
          ('Open **File** and set `G54`, see [the part](#place-the-stock).',
           '**File** öffnen und `G54` setzen, siehe [das Teil](#place-the-stock).'),
          ('Leave 0.4 mm of stock.', '0.4 mm Rohteil lassen.'), ('Open it.', 'Öffnen.'), ('Open this.', 'Öffnen.'),
          ('See **Place the stock**.', 'Siehe **Place the stock**.'),
          (BANNER, '**In Arbeit.** Die echten Docs: <{{url}}>.')]
LEAVE = '0.4 mm Rohteil lassen.'


class Feedback(test_pipeline.Pipeline):
    def setUp(self):
        super().setUp()
        self.put('docs/a.md', PAGE)
        self.put('docs/b.md', 'Leave 0.4 mm of stock.\n')
        self.put('assets/i18n/de.toml', '"File" = "Datei"\n')
        self.commit()
        m = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        for source, text in MEMORY:
            m.put('a', source, text, 'machine', '2026-12-19', [])
        m.save([])

    def issue(self, paragraph, suggestion, *more, **fields):
        """Runs the command on an issue as GitHub writes it."""
        f = {'what': 'translation', 'page': 'camcraft: docs/a.md', 'language': 'de', 'commit': '', 'paragraph': paragraph,
             'suggestion': suggestion, **fields}
        body = '\r\n\r\n'.join('### %s\r\n\r\n%s' % (label, f[name].replace('\n', '\r\n') or '_No response_')
                               for name, label in feedback.FIELDS.items())
        return self.run_body(body, *more)

    def run_body(self, body, *more, number=900):
        name = os.path.join(self.tmp.name, 'issue.json')
        with open(name, 'w', encoding='utf-8') as fh:
            json.dump({'number': number, 'body': body}, fh)
        # without the --lang of run_tool: the issue names the language
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = test_pipeline.docs_i18n.main([
                'feedback', '--repo', self.repo, '--ref', 'HEAD', '--path', 'docs', '--glossary', self.tmp.name,
                '--memory', os.path.join(self.tmp.name, 'memory'), '--issue', name, '--date', '2026-12-20', *more])
        return code, out.getvalue()

    def record(self, source):
        return Memory(os.path.join(self.tmp.name, 'memory'), 'de').records[key(source)]

    def files(self):
        with open(os.path.join(self.tmp.name, 'memory', 'de', 'a.jsonl'), encoding='utf-8') as fh:
            return fh.read()

    def test_the_labels_are_those_of_the_form(self):
        with open(FORM, encoding='utf-8') as fh:
            got = re.findall(r'(?m)^    id: (\w+)\n    attributes:\n      label: "(.*)"$', fh.read())
        self.assertEqual(got, list(feedback.FIELDS.items()))

    def test_nothing_is_stored_without_accept_and_then_one_record_is_changed(self):
        before = self.files()
        code, out = self.issue(LEAVE, '0.4 mm vom Rohteil stehen lassen.')
        self.assertEqual(code, 0, out)
        self.assertIn('English  Leave 0.4 mm of stock.\nnow      0.4 mm Rohteil lassen.\n'
                      'new      0.4 mm vom Rohteil stehen lassen.\n', out)
        self.assertIn('on 2 pages: a.md, b.md', out)
        self.assertEqual(self.files(), before)
        code, out = self.issue(LEAVE, '0.4 mm vom Rohteil stehen lassen.', '--accept')
        self.assertEqual(code, 0, out)
        r = self.record('Leave 0.4 mm of stock.')
        self.assertEqual((r['text'], r['reviewed'], r['date'], r['model']), (
            '0.4 mm vom Rohteil stehen lassen.', 'yes', '2026-12-20', 'machine, feedback CamCraftLabs#900'))
        old, new = before.split('\n'), self.files().split('\n')
        self.assertEqual([n for n, (a, b) in enumerate(zip(old, new)) if a != b], [2])  # no other line moved or changed
        self.assertEqual(len(old), len(new))

    def test_a_paragraph_copied_without_its_marks_is_found(self):
        _, out = self.issue('• x', 'y')
        self.assertIn('0 paragraphs of a.md (de) have the text', out)
        self.assertIn('from commit (not given), --ref is', out)
        for copied in ('Datei öffnen und G54 setzen, siehe das Teil.', '- 0.4 mm  Rohteil\nlassen.', '# Rohteil platzieren'):
            code, out = self.issue(copied, '', '--text', os.devnull)
            self.assertEqual(code, 1, out)
            self.assertIn('refused  empty translation', out)

    def test_the_labels_and_names_of_sections_go_back_to_english(self):
        code, out = self.issue('Datei öffnen und G54 setzen, siehe das Teil.',
                               '`G54` setzen in **Datei**, siehe [das Teil](#place-the-stock).', '--accept')
        self.assertEqual(code, 0, out)
        self.assertEqual(self.record(MEMORY[1][0])['text'], '`G54` setzen in **File**, siehe [das Teil](#place-the-stock).')
        code, out = self.issue('Siehe Rohteil platzieren.', 'Dazu **Rohteil platzieren**.', '--accept')
        self.assertEqual(code, 0, out)
        self.assertEqual(self.record('See **Place the stock**.')['text'], 'Dazu **Place the stock**.')

    def test_a_record_with_a_label_in_the_language_gets_the_english_one(self):
        m = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        r = m.records[key(MEMORY[1][0])]
        r['text'] = r['text'].replace('**File**', '**Datei**')
        m.save([])
        code, out = self.issue('Datei öffnen und G54 setzen, siehe das Teil.',
                               '**Datei** wählen, `G54` setzen, siehe [das Teil](#place-the-stock).', '--accept')
        self.assertEqual(code, 0, out)
        self.assertTrue(self.record(MEMORY[1][0])['text'].startswith('**File** wählen'))

    def test_a_lost_mark_number_or_label_is_refused(self):
        shown = '**Datei** öffnen und `G54` setzen, siehe [das Teil](#place-the-stock).'
        for old, new, why in (('`', '', 'lost `G54`'), ('(#place-the-stock)', '', 'code or links: lost'),
                              ('**Datei**', '**Ablage**', 'app labels: lost File'), ('setzen', 'setzen 2', 'numbers: new 2'),
                              ('setzen', 'set\nzen', 'line break'), ('setzen', '\u202esetzen', 'U+202E'),
                              ('setzen', '<!-- setzen', 'HTML or template')):
            code, out = self.issue(shown, shown.replace(old, new), '--accept')
            self.assertEqual(code, 1, out)
            self.assertIn(why, out)
            self.assertNotIn('\u202e', out)
        self.assertEqual(self.record(MEMORY[1][0])['reviewed'], 'no')

    def test_a_character_that_a_person_does_not_see_is_refused_and_shown_as_a_code(self):
        before = self.files()
        for c in ('\u200e\u200f\u061c\u202e\u2066'    # direction
                  '\u200b\u2060\ufeff\u00ad\u180e'    # no width
                  '\u2028\u2029\x85\x1b'              # line and paragraph separators, controls
                  '\U000e0061\ufe0f\U000e0100'        # a tag and variation selectors: they can carry a hidden text
                  '\u034f\u115f\u3164\uffa0\u2800'    # fillers and blanks
                  '\ue000\U000e0080'):                # private use, not assigned
            code, out = self.issue(LEAVE, '0.4 mm vom Rohteil%s stehen lassen.' % c, '--accept')
            self.assertEqual(code, 1, '%04X %s' % (ord(c), out))
            self.assertIn('characters that a reader does not see: U+%04X' % ord(c), out)
            self.assertIn('Rohteil\\%s stehen' % ('u%04x' if ord(c) < 0x10000 else 'U%08x') % ord(c), out)
            self.assertNotIn(c, out)
        self.assertEqual(self.files(), before)

    def test_a_joiner_is_shown_as_a_code_and_can_be_stored(self):
        for c in '\u200c\u200d':
            text = '0.4 mm vom Roh%steil stehen lassen.' % c
            code, out = self.issue(LEAVE, text, '--other-sense', 'stock')
            self.assertEqual(code, 0, out)
            self.assertIn('Roh\\u%04xteil' % ord(c), out)
            self.assertNotIn(c, out)
        self.assertEqual(self.issue(LEAVE, text, '--other-sense', 'stock', '--accept')[0], 0)
        self.assertEqual(self.record('Leave 0.4 mm of stock.')['text'], text)

    def test_a_part_of_a_paragraph(self):
        code, out = self.issue('öffnen und `G54` setzen', 'öffnen, `G54` setzen', '--accept')
        self.assertEqual(code, 0, out)
        self.assertTrue(self.record(MEMORY[1][0])['text'].startswith('**File** öffnen, `G54` setzen, siehe'))
        code, out = self.issue('öffnen, G54 setzen', 'x')
        self.assertEqual(code, 2)
        self.assertIn('only a part of the paragraph', out)

    def test_two_places_with_the_text_need_the_segment(self):
        code, out = self.issue('Öffnen.', 'Das öffnen.', '--accept')
        self.assertEqual(code, 2)
        self.assertIn('2 paragraphs of a.md', out)
        self.assertIn(key('Open it.'), out)
        code, out = self.issue('Öffnen.', 'Das öffnen.', '--accept', '--segment', key('Open this.'))
        self.assertEqual(code, 0, out)
        self.assertEqual([self.record(s)['text'] for s in ('Open it.', 'Open this.')], ['Öffnen.', 'Das öffnen.'])

    def test_the_banner_keeps_its_token(self):
        url = 'https://github.com/NeoTech/Camcraft/blob/main/docs/a.md'
        code, out = self.issue('In Arbeit. Die echten Docs: %s.' % url, '**Entwurf.** Die echten Docs: <%s>.' % url, '--accept')
        self.assertEqual(code, 0, out)
        self.assertEqual(self.record(BANNER)['text'], '**Entwurf.** Die echten Docs: <{{url}}>.')

    def test_a_glossary_violation_is_shown_and_other_sense_is_stored(self):
        self.assertIn('glossary "stock" needs one of', self.issue(LEAVE, '0.4 mm stehen lassen.')[1])
        code, out = self.issue(LEAVE, '0.4 mm stehen lassen.', '--other-sense', 'stock', '--accept')
        self.assertEqual(code, 0, out)
        self.assertNotIn('glossary', out)
        self.assertEqual(self.record('Leave 0.4 mm of stock.')['other_sense'], ['stock'])
        self.assertEqual(self.issue('Öffnen.', 'x', '--segment', key('Open it.'), '--other-sense', 'stock')[0], 1)

    def test_an_issue_about_the_english_text_stores_nothing(self):
        before = self.files()
        code, out = self.issue(LEAVE, 'Say why.', what='English text')
        self.assertEqual(code, 0, out)
        self.assertIn('change it at https://github.com/NeoTech/Camcraft/blob/main/docs/a.md', out)
        self.assertEqual(self.issue(LEAVE, 'Say why.', '--accept', what='English text')[0], 2)
        self.assertEqual(self.files(), before)

    def test_wrong_fields_are_errors(self):
        for fields, why in (({'language': '../../x'}, 'no language'), ({'language': 'de\x1b[2J'}, 'no language'),
                            ({'language': 'xx'}, 'no language'), ({'page': 'camcraft: docs/../a.md'}, 'no page'),
                            ({'page': 'solidcraft: docs/a.md'}, 'not about a page'), ({'what': 'all\x1b[2J'}, 'does not say')):
            code, out = self.issue(LEAVE, 'x', '--accept', **fields)
            self.assertEqual(code, 2, out)
            self.assertIn(why, out)
            self.assertNotIn('\x1b', out)
        self.assertIn('not from the docs feedback form', self.run_body('Hello')[1])

    def test_invalid_issue_numbers_cannot_become_review_provenance(self):
        body = '\n\n'.join('### %s\n\n%s' % (label, text) for label, text in zip(
            feedback.FIELDS.values(), ['translation', 'camcraft: docs/a.md', 'de', '', LEAVE,
                                       '0.4 mm vom Rohteil stehen lassen.']))
        before = self.files()
        for number in (0, -1, True, False, None, '900', 900.0):
            for args in ((), ('--accept',)):
                with self.subTest(number=number, args=args):
                    code, out = self.run_body(body, *args, number=number)
                    self.assertEqual(code, 2, out)
                    self.assertIn('positive integer issue number', out)
                    self.assertEqual(self.files(), before)
        code, out = self.run_body(body, '--accept', number=1)
        self.assertEqual(code, 0, out)
        self.assertEqual(self.record('Leave 0.4 mm of stock.')['model'],
                         'machine, feedback CamCraftLabs#1')

    def test_a_build_after_accept_passes_the_check(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer({})
        self.assertEqual(self.run_tool('apply', '--model', 'test')[0], 0)
        self.assertEqual(self.issue(LEAVE, '0.4 mm vom Rohteil stehen lassen.', '--accept')[0], 0)
        self.assertEqual(self.run_tool('build')[0], 0)
        code, out = self.run_tool('check')
        self.assertEqual(code, 0, out)
        self.assertIn('- 0.4 mm vom Rohteil stehen lassen.\n', self.page())


def load_tests(loader, _tests, _pattern):
    """Only the tests of this file, not those of `Pipeline` again."""
    return unittest.TestSuite(Feedback(n) for n in vars(Feedback) if n.startswith('test_'))


if __name__ == '__main__':
    unittest.main()
