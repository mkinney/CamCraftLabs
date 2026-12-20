# Provenance: tests of repeated headings, the shape of an answer file and a second round of jobs; our own text (CamCraftLabs#768).
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline  # noqa: E402  (its folder is on the path now; it adds the folder of the tool)
import checks  # noqa: E402
import segment  # noqa: E402

TWICE = '# Part\n\nSee [the second](#part-1).\n\n# Part\n\nText.\n'
TWICE_DE = {'Part': 'Teil', 'See [the second]⟦1⟧.': 'Siehe [den zweiten]⟦1⟧.', 'Text.': 'Wort.'}


def ids(text):
    return [name for name, _ in checks.heading_ids(segment.parse(text))]


class HeadingIds(unittest.TestCase):
    def test_a_repeated_heading_gets_the_next_free_number(self):
        self.assertEqual(ids('# Part\n\n## Part\n\n# Other\n\n# Part\n'), ['part', 'part-1', 'other', 'part-2'])
        self.assertEqual(ids('# Part\n\n# Part\n\n# Part 1\n'), ['part', 'part-1', 'part-1-1'])
        self.assertEqual(ids('# Part 1\n\n# Part\n\n# Part\n'), ['part-1', 'part', 'part-2'])

    def test_an_id_of_the_page_is_not_given_to_another_heading(self):
        self.assertEqual(ids('# Part\n\n# Part\n\n# Other {#part-1}\n'), ['part', 'part-2', 'part-1'])

    def test_a_link_past_the_last_repeat_finds_nothing(self):
        self.assertEqual(checks.anchor_errors(TWICE), [])
        self.assertEqual(checks.anchor_errors(TWICE.replace('#part-1', '#part-2')), ['no heading for the link #part-2'])


class Rounds(test_pipeline.Pipeline):
    def built(self, name):
        with open(os.path.join(self.tmp.name, 'out', name), encoding='utf-8') as fh:
            return fh.read()

    def test_a_link_to_a_repeated_heading_works_in_both_layouts(self):
        self.put('docs/a.md', TWICE)
        self.commit()
        _, (code, out) = self.translate(TWICE_DE)
        self.assertEqual(code, 0, out)
        for layout, name, second in (('folder', 'de/a.md', '<a id="part-1"></a>\n\n# Teil\n\nWort.'),
                                     ('suffix', 'a.de.md', '# Teil {#part-1}\n\nWort.')):
            self.run_tool('build', '--layout', layout)
            page = self.built(name)
            self.assertIn(second, page)
            self.assertEqual(page.count('part-1'), 2)  # the link and one heading
            code, out = self.run_tool('check', '--layout', layout)
            self.assertEqual(code, 0, out)
            with open(os.path.join(self.tmp.name, 'out', name), 'w', encoding='utf-8') as fh:
                fh.write(page.replace('id="part-1"', 'id="part"').replace('{#part-1}', '{#part}'))
            self.assertIn('no heading for the link #part-1', self.run_tool('check', '--layout', layout)[1])

    def test_an_answer_of_a_wrong_shape_is_refused_with_its_row(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        job = self.answer(test_pipeline.GERMAN)
        name = os.path.join(self.tmp.name, 'jobs', 'de', '01.answer.json')
        good = [{'id': s['id'], 'text': 'Hinweis'} for s in job['segments']]
        for bad in ({'other_sense': [1]}, {'other_sense': [None]}, {'other_sense': [['face']]}, {'other_sense': [{}]},
                    {'other_sense': None}, {'other_sense': 'face'}, {'text': None}, {'id': 7}, {'text': 'a\ud800'}):
            with open(name, 'w', encoding='utf-8') as fh:
                json.dump([good[0], dict(good[1], **bad)], fh)
            code, out = self.run_tool('apply', '--model', 'test')
            self.assertEqual(code, 2, (bad, out))
            self.assertIn('01.answer.json: row 2 ', out)
            self.assertFalse(os.path.exists(os.path.join(self.tmp.name, 'memory')), bad)

    def test_the_next_round_uses_a_new_folder(self):
        _, (code, out) = self.translate()
        self.assertEqual(code, 0, out)
        self.put('docs/a.md', test_pipeline.PAGE.replace('0.4 mm', '0.5 mm'))
        self.commit()
        code, out = self.run_tool('plan')
        self.assertEqual(code, 2)
        self.assertIn('give each round a new --jobs folder', out)
        folder = os.path.join(self.tmp.name, 'jobs', '2')
        code, out = self.run_tool('plan', '--jobs', folder)  # the last --jobs counts
        self.assertEqual(code, 0, out)
        with open(os.path.join(folder, 'de', '01.json'), encoding='utf-8') as fh:
            self.assertEqual([s['text'] for s in json.load(fh)['segments']],
                             ['Open ⟦1⟧ and leave 0.5 mm of stock, see [the part]⟦2⟧.'])


def load_tests(loader, _tests, _pattern):
    """Only the tests of this file: `Rounds` takes the helpers of `Pipeline`, not its tests again."""
    suite = loader.loadTestsFromTestCase(HeadingIds)
    suite.addTests(Rounds(n) for n in vars(Rounds) if n.startswith('test_'))
    return suite


if __name__ == '__main__':
    unittest.main()
