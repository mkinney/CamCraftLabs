# Provenance: our own tests of the fixes of the reviews of the readers' suggestions (CamCraftLabs#1256).
"""The nits of the reviews of #1257: a list with a plain dash, words of other languages, short sentences, a note in
brackets, a full stop at the end, more than one native language, and the other rejected-sense files. And the findings
of the round-2 review of #1282: an opinion inside a longer remark, the record files, a bracketed record, the full
stop of an abbreviation, and the country of the language itself."""
import contextlib
import io
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import suggestion_form as form  # noqa: E402
import suggestion_langs as langs  # noqa: E402
import suggestions as sg  # noqa: E402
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
        for text, lang in (('fine corsa', 'sv'), ('passe fine', 'sv'), ('Bad', 'de')):
            with self.subTest(text=text):
                r = result(chuck('chuck = ' + text, lang, now=now(lang, 'chuck')))
                self.assertEqual(len(cells(r, lang + '-review.tsv')), 1)
                self.assertEqual(r.question, '')

    def test_a_plain_opinion_after_a_term_is_a_remark(self):
        for text in ('= fine', ': fine', '= fine.', '= is fine', '= is bad', '= bad', '= bad translation', '= fine by me',
                     '= a bad one', '= is', '= fine (I think)'):
            with self.subTest(text=text):
                r = result(chuck('chuck ' + text, now=now('sv', 'chuck')))
                self.assertEqual(r.rows, {})
                self.assertTrue(r.question)
                self.assertIn('reads like a remark', r.person[0])
        # `translation` is a movement in French, and `test` a word of many languages: no opinion by themselves.
        for text in ('translation', 'test'):
            with self.subTest(text=text):
                self.assertEqual(sorted(result(chuck('chuck = ' + text)).rows), ['sv-review.tsv'])

    def test_a_lone_word_of_an_opinion_is_no_word_and_gets_a_question(self):
        for text in ('fine', 'bad', 'is'):
            with self.subTest(text=text):
                r = result(chuck(text))
                self.assertEqual(r.rows, {})
                self.assertTrue(r.question)

    def test_an_opinion_inside_a_longer_text_is_a_remark(self):
        # The round-2 review of #1282 found an opinion word inside a longer remark: every one of these gave a
        # starred word. `is` is no word of any language of the glossary; `looks` and `seems` are FILLER; a language
        # name beside an opinion is a remark about the language; `fine` or `bad` in a comma or three words is a remark.
        for text in ('chuck = nyttord is more common', 'chuck = nyttord is used in Sweden',
                     'chuck = fine, but nyttord is common', 'chuck = looks fine', 'chuck = seems bad',
                     'chuck = bad Swedish', 'chuck = bad Deutsch', 'chuck = bad Français', 'chuck = fine Türkçe',
                     'chuck = fine for chuck', 'chuck = fine, but useful'):
            with self.subTest(text=text):
                r = result(chuck(text, now=now('sv', 'chuck')))
                self.assertEqual(r.rows, {})
                self.assertTrue(r.question)
                self.assertIn('reads like a remark', r.person[0])

    def test_a_longer_phrase_with_fine_as_a_word_of_the_language_is_a_word(self):
        # The review of #1325: `fine` is a word of these languages, so the number of words says nothing there.
        for text, lang in (('filettatura a passo fine', 'it'), ('rugosità molto fine', 'it'), ('rugosité très fine', 'fr'),
                           ('brouillard à goutte fine', 'fr'), ('meget fine gevind', 'da'), ('svært fine gjenger', 'no')):
            with self.subTest(text=text):
                self.assertFalse(sg.remark(text, lang))
        # An English opinion is a remark there too, and in the other languages the number of words still counts.
        for text, lang in (('fine for chuck', 'it'), ('mandrin looks fine', 'fr'), ('fine, but useful', 'fr'),
                           ('fine Italian word', 'it'), ('bad old word', 'it'), ('rugosità molto fine', 'sv')):
            with self.subTest(text=text, lang=lang):
                self.assertTrue(sg.remark(text, lang))

    def test_the_words_for_to_and_bad_of_danish_norwegian_and_german_are_words(self):
        # The audit after the merge of #1325: `for`, `to` and `bad` are words of da and no, and `Bad` the bath is a
        # German noun with its capital, so these phrases are words, not remarks.
        for text, lang in (('værktøj for fine gevind', 'da'), ('to fine gevind', 'da'),
                           ('galvanisk bad til emne', 'da'), ('verktøy for fine gjenger', 'no'),
                           ('heißes Bad mit Öl', 'de')):
            with self.subTest(text=text, lang=lang):
                self.assertFalse(sg.remark(text, lang))
        # An English opinion is still a remark there: a trigger word beside `fine`, an opinion of the subset rule, or
        # `bad` in lower case in German, where the noun stands with its capital.
        for text, lang in (('mandrin looks fine', 'da'), ('fine by meg', 'no'), ('Bad translation', 'de'),
                           ('bad old word', 'de'), ('bad chuck mit Öl', 'de')):
            with self.subTest(text=text, lang=lang):
                self.assertTrue(sg.remark(text, lang))

    def test_a_phrase_with_a_word_of_the_language_gives_a_row_end_to_end(self):
        # The five phrases of the audit after the merge of #1325, end to end: a native reader gets a row, not a question.
        for text, lang, file in (('chuck = værktøj for fine gevind', 'Danish (da)', 'da-review.tsv'),
                                 ('chuck = to fine gevind', 'Danish (da)', 'da-review.tsv'),
                                 ('chuck = galvanisk bad til emne', 'Danish (da)', 'da-review.tsv'),
                                 ('chuck = verktøy for fine gjenger', 'Norwegian (no)', 'no-review.tsv'),
                                 ('chuck = heißes Bad mit Öl', 'German (de)', 'de-review.tsv')):
            with self.subTest(text=text):
                r = result(chuck(text, lang))
                row, = cells(r, file)
                self.assertEqual((row['reviewer_term'], row['status']), (text.split(' = ')[1], 'reviewer-term'))
                self.assertEqual(r.question, '')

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

    def test_a_note_before_a_full_stop_and_two_notes_are_cut(self):
        for text in ('chuck - nyttord (in a lathe).', 'chuck = nyttord (a) (b)', 'chuck = nyttord (a) (b).'):
            with self.subTest(text=text):
                r = result(chuck(text, now=now('sv', 'chuck')))
                self.assertEqual(cells(r, 'sv-review.tsv')[0]['reviewer_term'], 'nyttord')
                self.assertIn('a note in brackets', ' '.join(r.person))
        for text in ('vratilo (spona).', 'vratilo (spona) (u radionici)'):  # the bracket of the glossary's word stays
            with self.subTest(text=text):
                row, = cells(result(issue(text='chuck = ' + text, language='hr', native='Yes')), 'hr-review.tsv')
                self.assertEqual((row['status'], row['shown_term']), ('confirmed', 'vratilo (spona)'))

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

    def test_the_person_is_told_when_a_full_stop_was_the_end_of_the_sentence(self):
        # The round-2 review of #1282: an abbreviation loses its full stop, so the person is told of every cut stop.
        r = result(chuck('chuck = innendurchm.', 'German (de)', now=now('de', 'chuck')))
        row, = cells(r, 'de-review.tsv')
        self.assertEqual(row['reviewer_term'], 'innendurchm')
        self.assertIn('full stop', ' '.join(r.person))
        r = result(chuck('chuck = nyttord.'))
        self.assertIn('full stop', ' '.join(r.person))
        r = result(chuck('chuck = nyttord'))
        self.assertNotIn('full stop', ' '.join(r.person))
        # A mark of the page loses its stop too, and it has no line that asks "is it a word".
        for better, told in (('innendurchm.', True), ('innendurchm', False)):
            with self.subTest(mark=better):
                r = result(issue(text='see the marks', language='German (de)', native='Yes',
                                 marks='de | chuck | %s | better: %s' % (now('de', 'chuck'), better)))
                row, = cells(r, 'de-review.tsv')
                self.assertEqual(row['reviewer_term'], 'innendurchm')
                self.assertEqual('full stop' in ' '.join(r.person), told)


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

    def test_the_country_of_the_language_itself_is_set_aside(self):
        # The round-2 review of #1282: `Mandarin Chinese`, `Norwegian (Bokmål)`, `Deutsch (Österreich)`,
        # `Japanese (Japan)` gave the question.
        for text, want in (('Mandarin Chinese', ['zh-CN']), ('Norwegian (Bokmål)', ['no']),
                           ('Deutsch (Österreich)', ['de']), ('Japanese (Japan)', ['ja']),
                           ('Spanish (España)', ['es']), ('Portuguese (Brasil)', ['pt']),
                           ('Dutch (België)', ['nl']), ('Swedish (Sverige)', ['sv']),
                           ('Romanian (Romania)', ['ro']), ('Romanian (Moldova)', ['ro']), ('Română (România)', ['ro'])):
            with self.subTest(text=text):
                self.assertEqual(langs.codes(text), want)
        # A country in a script that is not Latin is not understood, as every other text in brackets is not.
        self.assertEqual(langs.codes('Japanese (日本語)'), [])
        # Nynorsk is the other written standard: the names of `no` are Bokmål, so it gives the question, as alone.
        for text in ('Nynorsk', 'Norwegian (Nynorsk)'):
            with self.subTest(text=text):
                self.assertEqual(langs.codes(text), [])

    def test_a_bracket_that_can_change_the_language_is_no_guess(self):
        for text, want in (('Chinese (Taiwan)', ['zh-TW']), ('Mandarin (Taiwan)', ['zh-TW']), ('Chinese language (Taiwan)', ['zh-TW']),
                           ('Chinese (traditional characters)', ['zh-TW']), ('Chinese (China)', ['zh-CN']),
                           ('Chinese (simplified characters)', ['zh-CN']), ('Chinese (Hong Kong)', []), ('Chinese (Cantonese)', []),
                           ('Mandarin (Hong Kong)', []), ('Chinese (Macau)', []), ('Swedish (not native)', []),
                           ('Spanish (Catalan)', []), ('Swedish ()', []), ('Swedish (Finland) (not native)', [])):
            with self.subTest(text=text):
                self.assertEqual(langs.codes(text), want)
        for text in ('Chinese (Taiwan)', 'Chinese (Hong Kong)', 'Chinese (Cantonese)'):
            with self.subTest(text=text):  # traditional characters reach no file of zh-CN
                self.assertEqual(result(chuck('chuck = \u65b0\u593e\u982d', text)).rows, {})


class NativeTests(unittest.TestCase):
    def test_a_yes_to_more_than_one_language_asks_which_one(self):
        r = result(issue(text='see the marks', language='Swedish (sv), German (de)', native='Yes',
                         marks='sv | chuck | %s | better: nyttord\nde | chuck | %s | better: anderswort'
                         % (now('sv', 'chuck'), now('de', 'chuck'))))
        self.assertEqual(sorted(r.rows), ['de-reader.tsv', 'sv-reader.tsv'])
        self.assertRegex(' '.join(r.person), 'which one')

    def test_right_with_two_native_languages_does_not_say_that_the_reader_is_not_native(self):
        given = dict(text='see the marks', language='Swedish (sv), German (de)', marks='sv | chuck | %s | right' % now('sv', 'chuck'))
        for native, no_native in (('Yes', False), ('No', True)):
            with self.subTest(native=native):
                r, out = result(issue(native=native, **given)), io.StringIO()
                self.assertEqual(r.rows, {})
                with contextlib.redirect_stdout(out):
                    sg.show(r, GLOSSARY)
                self.assertEqual('no native reader' in out.getvalue(), no_native)
                self.assertEqual('not a native reader' in out.getvalue(), no_native)
                self.assertEqual('the word is right' in out.getvalue(), not no_native)


class RejectedTests(unittest.TestCase):
    def test_a_word_of_another_record_gives_a_row_and_the_record_is_named(self):
        # The round-2 review of #1282: the other *rejected*.tsv files are a record of the page, not a ban. The row
        # goes in, and the person reads the record with its sense, for a native reader as for any other.
        bad = tb.tsv(str(Path(GLOSSARY) / 'sv-web-rejected.tsv'))[0]
        cases = (('Yes', 'sv-review.tsv', 'reviewer_source', 'native reader, issue 12; Åsa Ek'),
                 ('No', 'sv-reader.tsv', 'source', 'reader suggestion, issue 12, 2026-12-24; Åsa Ek'))
        for native, file, column, source in cases:
            with self.subTest(native=native):
                r = result(issue(text='%s = %s' % (bad['term'], bad['rejected_word']), language='sv', native=native,
                                 thanks='Åsa Ek'))
                row, = cells(r, file)
                self.assertEqual(row['term'], bad['term'])
                self.assertEqual(row[column], source)
                self.assertIn('sv-web-rejected.tsv', ' '.join(r.person))
                self.assertIn('a word for another trade', ' '.join(r.person))

    def test_a_record_does_not_change_the_name_to_thank_of_the_next_word(self):
        # The review of #1325: the file name of the record took the place of the reader's name in every later row.
        bad = tb.tsv(str(Path(GLOSSARY) / 'sv-web-rejected.tsv'))[0]
        text = '%s = %s\nchuck = nyttord' % (bad['term'], bad['rejected_word'])
        for native, file, column, source in (('Yes', 'sv-review.tsv', 'reviewer_source', 'native reader, issue 12'),
                                             ('No', 'sv-reader.tsv', 'source', 'reader suggestion, issue 12, 2026-12-24')):
            for thanks, end in (('Åsa Ek', '; Åsa Ek'), ('', '')):
                with self.subTest(native=native, thanks=thanks):
                    r = result(issue(text=text, language='sv', native=native, thanks=thanks))
                    self.assertIn('sv-web-rejected.tsv', ' '.join(r.person))
                    self.assertEqual({row['term']: row[column] for row in cells(r, file)},
                                     {bad['term']: source + end, 'chuck': source + end})

    def test_rejected_senses_still_refuses_the_word(self):
        # rejected-senses.tsv is the book pass read against the sense the term wants: it refuses the row.
        bad = tb.tsv(str(Path(GLOSSARY) / 'rejected-senses.tsv'))[0]
        r = result(issue(text='%s = %s' % (bad['term'], bad['rejected_word']), language=bad['language'], native='Yes'))
        self.assertEqual(r.rows, {})
        self.assertIn('rejected-senses.tsv', ' '.join(r.person))

    def test_a_word_that_the_glossary_shows_is_confirmed_in_every_way_of_writing(self):
        # The review of #1325: the word stands in rejected-senses.tsv too, and only some ways of writing it were refused.
        for text in ('materiaal', 'materiaal.', 'materiaal (from work)', 'materiaal. (from work)'):
            with self.subTest(text=text):
                row, = cells(result(issue(text='stock = ' + text, language='nl', native='Yes')), 'nl-review.tsv')
                self.assertEqual((row['status'], row['shown_term']), ('confirmed', 'materiaal'))
        for mark in ('right', 'better: materiaal'):
            with self.subTest(mark=mark):
                r = result(issue(text='see the marks', language='nl', native='Yes', marks='nl | stock | materiaal | ' + mark))
                self.assertEqual(cells(r, 'nl-review.tsv')[0]['status'], 'confirmed')

    def test_a_record_is_named_in_every_way_of_writing(self):
        # The review of #1325: a full stop before a note in brackets hid the record.
        for text in ('redskap', 'redskap.', 'redskap (from work)', 'redskap (from work).', 'redskap. (from work)'):
            with self.subTest(text=text):
                r = result(issue(text='tool = ' + text, language='sv', native='Yes'))
                self.assertEqual(cells(r, 'sv-review.tsv')[0]['reviewer_term'], 'redskap')
                self.assertEqual(sum('sv-web-rejected.tsv' in line for line in r.person), 1)

    def test_a_bracketed_record_is_found_when_the_bracket_is_cut(self):
        # The round-2 review of #1282: the bracket was cut before the rejected files were read, so the record of
        # `masa mendahulu (lead time)` gave no hint. The record names the word as the reader wrote it.
        r = result(issue(text='chuck = kerah (collet)', language='ms', native='Yes'))
        row, = cells(r, 'ms-review.tsv')
        self.assertEqual(row['reviewer_term'], 'kerah')
        self.assertIn('ms-web-rejected.tsv', ' '.join(r.person))
        self.assertIn('the collet, not the chuck', ' '.join(r.person))


if __name__ == '__main__':
    unittest.main()
