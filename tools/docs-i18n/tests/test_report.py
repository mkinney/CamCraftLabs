# Provenance: tests of "Report a wrong translation": the ids of the segments of a built page, the way of such an issue into the memory, and the segments of a glossary term; our own text (CamCraftLabs#1108).
import os
import sys
import unittest
from urllib.parse import parse_qs, urlsplit

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_feedback  # noqa: E402  (its folder is on the path now; it adds the folder of the tool)
import report  # noqa: E402
from memory import Memory, key  # noqa: E402

LEAVE = 'Leave 0.4 mm of stock.'
BETTER = '0.4 mm vom Rohteil stehen lassen.'


def record(source, text):
    return {'hash': key(source), 'source': source, 'text': text}


class Match(unittest.TestCase):
    def test_a_text_is_found_also_with_its_labels_in_the_language(self):
        records = [record('Open **File** now.', '**File** jetzt öffnen.'), record('Yes', '是'), record('Go.', 'Los: <{{url}}>.')]
        self.assertEqual(report.match(['**Datei** jetzt öffnen.', '是', 'Los: <https://x.example/a>.', '10', 'Neu'], records,
                                      'https://x.example/a'), [key('Open **File** now.'), key('Yes'), key('Go.'), '', ''])

    def test_two_english_texts_with_one_translation_give_no_id(self):
        records = [record('Option', '选项'), record('Options', '选项')]
        self.assertEqual(report.match(['选项'], records), [''])

    def test_the_same_text_wins_over_one_with_another_label(self):
        records = [record('**Open**', '**Open**'), record('**Close**', '**Close**')]
        self.assertEqual(report.match(['**Close**', '**Zu**'], records), [key('**Close**'), ''])


class Link(unittest.TestCase):
    def test_the_link_has_the_page_the_language_and_the_segment_and_nothing_else(self):
        url = report.link('camcraft', 'docs/user-guide', 'guide/a (b).md', 'de', key(LEAVE))
        self.assertNotRegex(url, r'[ ()"<>]')
        self.assertEqual({k: v[0] for k, v in parse_qs(urlsplit(url).query).items()}, {
            'template': 'docs-wrong-translation.yml', 'title': 'docs translation: camcraft guide/a (b).md (de)',
            'page': 'camcraft: docs/user-guide/guide/a (b).md', 'language': 'de', 'segment': key(LEAVE)})
        self.assertNotIn('segment', report.link('camcraft', 'docs/user-guide', 'a.md', 'de'))

    def test_the_label_is_english_without_a_file_of_the_language(self):
        self.assertEqual(report.label('de'), ('Falsche Übersetzung melden', 'de'))
        self.assertEqual(report.label('xx'), ('Report a wrong translation', 'en'))

    def test_the_issues_about_a_translation(self):
        page = '### Page\r\n\r\ncamcraft: docs/a.md\r\n\r\n### Language\r\n\r\nzh-CN\r\n\r\n### Segment\r\n\r\nx'
        self.assertEqual(report.about(page), ('camcraft', 'docs/a.md', 'zh-CN'))
        self.assertEqual(report.about('### What to fix\n\ntranslation\n\n' + page), ('camcraft', 'docs/a.md', 'zh-CN'))
        self.assertIsNone(report.about('### What to fix\n\nEnglish text\n\n' + page))
        self.assertIsNone(report.about('Page: camcraft, Language: de'))


class Report(test_feedback.Feedback):
    """An issue of the form docs-wrong-translation.yml, on the pages and the memory of test_feedback."""

    def report(self, suggestion, *more, segment='', paragraph='', page='camcraft: docs/a.md'):
        fields = {'page': page, 'language': 'de', 'segment': segment, 'paragraph': paragraph, 'suggestion': suggestion}
        return self.run_body('\r\n\r\n'.join('### %s\r\n\r\n%s' % (label, fields[name] or '_No response_')
                                             for name, label in report.FIELDS.items()), *more)

    def status(self, *terms):
        return self.run_tool('status', '--glossary', self.tmp.name, *(x for t in terms for x in ('--term', t)))

    def test_the_id_gives_the_four_texts_and_accept_stores_the_proposal(self):
        before = self.files()
        code, out = self.report(BETTER, segment=key(LEAVE))
        self.assertEqual(code, 0, out)
        self.assertIn('segment %s, reviewed: no' % key(LEAVE), out)
        self.assertIn('English  Leave 0.4 mm of stock.\nnow      0.4 mm Rohteil lassen.\nnew      %s\n' % BETTER, out)
        self.assertIn('term     "stock": Rohteil; Rohling\n', out)
        self.assertIn('correct data/glossary first', out)
        self.assertEqual(self.files(), before)
        self.assertEqual(self.report(BETTER, '--accept', segment=key(LEAVE))[0], 0)
        r = self.record(LEAVE)
        self.assertEqual((r['text'], r['reviewed']), (BETTER, 'yes'))

    def test_the_id_tells_two_equal_translations_apart(self):
        self.assertEqual(self.report('Das öffnen.', '--accept', segment=key('Open this.'))[0], 0)
        self.assertEqual([self.record(s)['text'] for s in ('Open it.', 'Open this.')], ['Öffnen.', 'Das öffnen.'])

    def test_one_sentence_of_the_segment(self):
        code, out = self.report('vom Rohteil stehen lassen', '--accept', segment=key(LEAVE), paragraph='Rohteil lassen')
        self.assertEqual(code, 0, out)
        self.assertEqual(self.record(LEAVE)['text'], BETTER)

    def test_a_flag_that_was_copied_with_the_text_is_removed(self):
        for paragraph in ('0.4 mm Rohteil lassen.' + report.FLAG, '0.4 mm Rohteil lassen. %s\ufe0e' % report.FLAG):
            for segment in (key(LEAVE), ''):
                code, out = self.report(BETTER, segment=segment, paragraph=paragraph)
                self.assertEqual(code, 0, out)
        body = {'what': 'translation', 'page': 'camcraft: docs/a.md', 'language': 'de', 'commit': 'x',
                'paragraph': '0.4 mm Rohteil lassen.' + report.FLAG, 'suggestion': BETTER + report.FLAG}
        code, out = self.run_body('\n\n'.join('### %s\n\n%s' % (label, body[name])  # the "Suggest a change" form
                                              for name, label in test_feedback.feedback.FIELDS.items()), '--accept')
        self.assertEqual(code, 0, out)
        self.assertEqual(self.record(LEAVE)['text'], BETTER)

    def test_a_much_shorter_proposal_is_pointed_out(self):
        self.assertIn('much shorter', self.report('Öffnen.', segment=key(LEAVE))[1])
        self.assertNotIn('much shorter', self.report(BETTER, segment=key(LEAVE))[1])

    def test_a_segment_that_is_gone_is_looked_for_by_its_text(self):
        code, out = self.report(BETTER, segment='0' * 16, paragraph='0.4 mm Rohteil lassen.')
        self.assertEqual(code, 0, out)
        self.assertIn('segment %s' % key(LEAVE), out)
        code, out = self.report(BETTER, '--accept', segment='0' * 16)
        self.assertEqual(code, 2, out)
        self.assertIn('the issue has no sentence to look for', out)
        self.assertNotIn('most similar', out)

    def test_a_wrong_or_empty_segment_is_an_error(self):
        for fields, why in (({'segment': '../x\x1b[2J'}, 'is not the id of a segment'), ({}, 'names no segment and no sentence'),
                            ({'segment': key(LEAVE), 'page': 'camcraft: docs/zz.md'}, 'there is no page')):
            code, out = self.report(BETTER, '--accept', **fields)
            self.assertEqual(code, 2, out)
            self.assertIn(why, out)
            self.assertNotIn('\x1b', out)
        self.assertEqual(self.record(LEAVE)['reviewed'], 'no')

    def test_a_language_with_another_name_in_the_glossary(self):
        folder = os.path.join(self.tmp.name, 'memory')
        os.rename(os.path.join(folder, 'de'), os.path.join(folder, 'xx-YY'))
        report.TAGS['xx-YY'] = 'de'
        self.addCleanup(report.TAGS.pop, 'xx-YY')
        fields = {'page': 'camcraft: docs/a.md', 'language': 'xx-YY', 'segment': key(LEAVE), 'paragraph': '_No response_',
                  'suggestion': BETTER}
        code, out = self.run_body('\n\n'.join('### %s\n\n%s' % (label, fields[name])
                                              for name, label in report.FIELDS.items()))
        self.assertEqual(code, 0, out)
        self.assertIn('term     "stock": Rohteil; Rohling', out)

    def test_status_lists_each_segment_of_a_term(self):
        code, out = self.status('stock')
        self.assertEqual(code, 0, out)
        self.assertIn('de: "stock" (Rohteil; Rohling) is in 3 segments\n', out)
        self.assertIn('%s  a.md, b.md  glossary word\n    0.4 mm Rohteil lassen.' % key(LEAVE), out)
        self.assertIn('%s  a.md  only in a label' % key('See **Place the stock**.'), out)
        self.assertNotIn(key('Open it.'), out)
        self.assertNotIn('is in', self.status()[1])

    def test_status_after_the_glossary_is_corrected(self):
        with open(os.path.join(self.tmp.name, 'de.tsv'), encoding='utf-8') as fh:
            rows = fh.read()
        with open(os.path.join(self.tmp.name, 'de.tsv'), 'w', encoding='utf-8') as fh:
            fh.write(rows.replace('Rohteil; Rohling', 'Halbzeug'))
        self.assertIn('%s  a.md, b.md  no glossary word' % key(LEAVE), self.status('stock')[1])
        m = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        m.review(key(LEAVE), '0.4 mm Halbzeug lassen.', 'x', '2026-12-23', [])
        m.save([])
        self.assertIn('%s  a.md, b.md  glossary word, reviewed' % key(LEAVE), self.status('stock')[1])

    def test_status_refuses_a_term_that_the_glossary_does_not_have(self):
        code, out = self.status('nonsense')
        self.assertEqual(code, 2, out)
        self.assertIn('the glossary has no term "nonsense" for de', out)


def load_tests(loader, _tests, _pattern):
    """Only the tests of this file, not those of `Feedback` again."""
    return unittest.TestSuite(c(n) for c in (Match, Link, Report) for n in vars(c) if n.startswith('test_'))


if __name__ == '__main__':
    unittest.main()
