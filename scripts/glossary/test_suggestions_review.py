# Provenance: our own tests of the fixes of the reviews of the readers' suggestions (CamCraftLabs#1256).
"""The nits of the reviews of #1257: a list with a plain dash, words of other languages, short sentences, a note in
brackets, a full stop at the end, more than one native language, and the other rejected-sense files."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import suggestion_form as form  # noqa: E402
import suggestion_langs as langs  # noqa: E402
import termbase as tb  # noqa: E402
from test_suggestions import GLOSSARY, chuck, cells, issue, now, result  # noqa: E402


class DashTests(unittest.TestCase):
    def test_a_list_with_a_plain_dash_is_split(self):
        for line, word in (('chuck - nyttord', 'nyttord'), ('chuck \u2013 nyttord', 'nyttord'),
                           ('chuck \u2014 nyttord', 'nyttord'), ('chuck - spänn-chuck', 'spänn-chuck')):
            with self.subTest(line=line):
                row, = cells(result(issue(text=line, language='sv', native='Yes')), 'sv-review.tsv')
                self.assertEqual(row['reviewer_term'], word)
        # The dash is a separator with a space on each side: a hyphen inside a word is no separator, and a remark
        # after the term is still a remark.
        r = result(chuck('chuck - this is wrong'))
        self.assertEqual(r.rows, {})
        self.assertIn('reads like a remark', r.person[0])


class WordTests(unittest.TestCase):
    def test_a_phrase_with_a_word_of_another_language_is_a_word(self):
        # 'fine', 'bad' and 'is' are words of other languages, so a phrase with them is a word, not a remark.
        for text in ('fine corsa', 'Bad', 'passe fine'):
            with self.subTest(text=text):
                r = result(chuck('chuck = ' + text, now=now('sv', 'chuck')))
                self.assertEqual(len(cells(r, 'sv-review.tsv')), 1)
                self.assertEqual(r.question, '')

    def test_a_lone_word_of_an_opinion_is_no_word_and_gets_a_question(self):
        for text in ('fine', 'bad', 'is'):
            with self.subTest(text=text):
                r = result(chuck(text))
                self.assertEqual(r.rows, {})
                self.assertTrue(r.question)

    def test_a_short_sentence_is_no_word(self):
        for text in ('I would say nyttord', 'chuck = I would say nyttord', 'chuck = bra', 'chuck = stämmer'):
            with self.subTest(text=text):
                r = result(chuck(text, now=now('sv', 'chuck')))
                self.assertEqual(r.rows, {})
                self.assertTrue(r.question)

    def test_a_note_in_brackets_is_not_part_of_the_word(self):
        r = result(chuck('chuck = nyttord (in a lathe)', now=now('sv', 'chuck')))
        row, = cells(r, 'sv-review.tsv')
        self.assertEqual(row['reviewer_term'], 'nyttord')
        self.assertIn('a note in brackets', ' '.join(r.person))

    def test_a_bracketed_word_of_the_glossary_stays_whole(self):
        # The glossary has the whole word: it is the word the reader confirms, bracket and all.
        row, = cells(result(issue(text='chuck = vratilo (spona)', language='hr', native='Yes')), 'hr-review.tsv')
        self.assertEqual((row['status'], row['shown_term']), ('confirmed', 'vratilo (spona)'))
        # A bracket the glossary does not have is a note: the word stays, and the note stays on the issue.
        r = result(issue(text='chuck = vratilo (drugo)', language='hr', native='Yes'))
        row, = cells(r, 'hr-review.tsv')
        self.assertEqual(row['reviewer_term'], 'vratilo')
        self.assertIn('a note in brackets', ' '.join(r.person))

    def test_one_full_stop_at_the_end_is_the_end_of_the_sentence(self):
        row, = cells(result(chuck('chuck = nyttord.', now=now('sv', 'chuck'))), 'sv-review.tsv')
        self.assertEqual(row['reviewer_term'], 'nyttord')
        row, = cells(result(chuck('nyttord.')), 'sv-review.tsv')
        self.assertEqual(row['reviewer_term'], 'nyttord')
        self.assertEqual(result(chuck('chuck = no.')).rows, {})  # a remark keeps its full stop off
        self.assertEqual(form.word('...'), '')
        self.assertEqual(form.word('x..'), '')


class LangTests(unittest.TestCase):
    def test_a_qualifier_and_the_word_language_are_set_aside(self):
        for text, want in (('Swedish (Finland)', ['sv']), ('Spanish (Mexico)', ['es']), ('Swedish language', ['sv']),
                           ('Norwegian language', ['no']), ('Mandarin', ['zh-CN']), ('Flemish', ['nl']),
                           ('Swedish (Finland) and Dutch', ['sv', 'nl'])):
            with self.subTest(text=text):
                self.assertEqual(langs.codes(text), want)
        # A qualifier that is a code still names the language of the code, and a name that is not understood stays out.
        self.assertEqual(langs.codes('Swedish (sv)'), ['sv'])
        self.assertEqual(langs.codes('Klingon (Empire)'), [])


class NativeTests(unittest.TestCase):
    def test_a_yes_to_more_than_one_language_asks_which_one(self):
        r = result(issue(text='see the marks', language='Swedish (sv), German (de)', native='Yes',
                         marks='sv | chuck | %s | better: nyttord\nde | chuck | %s | better: anderswort'
                         % (now('sv', 'chuck'), now('de', 'chuck'))))
        self.assertEqual(sorted(r.rows), ['de-reader.tsv', 'sv-reader.tsv'])
        self.assertRegex(' '.join(r.person), 'which one')


class RejectedTests(unittest.TestCase):
    def test_every_rejected_file_is_read_and_its_name_is_given(self):
        bad = tb.tsv(str(Path(GLOSSARY) / 'sv-web-rejected.tsv'))[0]
        r = result(issue(text='%s = %s' % (bad['term'], bad['rejected_word']), language='sv', native='Yes'))
        self.assertEqual(r.rows, {})
        self.assertIn('sv-web-rejected.tsv', ' '.join(r.person))


if __name__ == '__main__':
    unittest.main()
