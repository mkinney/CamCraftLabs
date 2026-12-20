# Provenance: checks that pass-4 vendor rows in another sense are recorded and never offered (CamCraftLabs#593); our own code.
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase  # noqa: E402

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'glossary')
RECORD = 'rejected-senses-vendor-2.tsv'
VENDOR = re.compile(r'^([a-z]{2}(?:-CN)?)-vendor-2\.tsv$')
SOURCE = re.compile(r'^([A-Z0-9][A-Z0-9-]*) pp?\. \d+(-\d+)?$')
# `not axis travel`, `other than the machine`; but `noun not seen` or `term not used there` is about the page's words
DENIES = re.compile(r'\bnot (?!(?:in|found|seen|there|shown|agreed|used|needed|clearly|CN)\b)|\bother than ')
# terms.tsv gives two shop senses (lead-in and thread lead, the surface and the facing operation). The UI sense of
# control, table or condition does not count: README says that the native term is for the shop sense only.
BOTH_SENSES = {'lead', 'face'}


def tsv(name):
    return termbase.tsv(os.path.join(ROOT, name))


def denies(row):
    return row['term'] not in BOTH_SENSES and bool(DENIES.search(row['note']))


def key(row, word):
    return row['language'], row['term'], row[word].lower(), row['source']


class VendorSenses(unittest.TestCase):
    def setUp(self):
        self.record = tsv(RECORD)
        self.vendor = [r for n in sorted(os.listdir(ROOT)) if VENDOR.match(n) for r in tsv(n)]
        self.assertTrue(self.record and self.vendor)

    def test_the_record_cites_an_edition_and_names_the_sense(self):
        rank = {t['term']: t['rank'] for n in ('terms.tsv', 'terms-more.tsv') for t in tsv(n)}
        ids = {s['id'] for n in ('book-sources.tsv', 'vendor-sources.tsv') for s in tsv(n) if s['kind'] == 'manual'}
        for r in self.record:
            name = ' '.join(key(r, 'rejected_word'))
            self.assertEqual(r['rank'], rank[r['term']], name)
            m = SOURCE.match(r['source'])
            self.assertTrue(m and m.group(1) in ids, name)
            self.assertTrue(r['rejected_word'] and r['actual_sense'], name)

    def test_no_vendor_row_denies_the_sense_it_is_offered_for(self):
        self.assertEqual([key(r, 'native_term') for r in self.vendor if denies(r)], [])
        for note in ('back counterboring sense, not boring', 'cutter sense, other than the machine'):
            self.assertTrue(denies({'term': 'mill', 'note': note}), note)
        for note in ('verb form; noun entrada not seen', 'differs from Anfahrweg', 'cutting tool; domain 3606, not agreed'):
            self.assertFalse(denies({'term': 'entry', 'note': note}), note)
        self.assertTrue(denies({'term': 'control', 'note': 'UI sense, other than the CNC unit'}))
        self.assertFalse(denies({'term': 'lead', 'note': 'thread lead, not a lead-in move'}))

    def test_a_recorded_reading_is_never_offered(self):
        """Neither lookup nor export gives it. The word may come from another page that has the wanted sense."""
        bad = {key(r, 'rejected_word') for r in self.record}
        for lang in sorted({r['language'] for r in self.record}):
            offered = termbase.language_rows(ROOT, lang)
            self.assertEqual([key(r, 'native_term') for r in offered if key(r, 'native_term') in bad], [], lang)

    def test_best_export_does_not_pick_a_wrong_sense(self):
        """The two cases of the review of PR 781, and two that had no word of denial in the note."""
        for lang, term, word in (('cs', 'boring', 'zahloubení'), ('de', 'outside diameter', 'Kopfkreisdurchmesser'),
                                 ('pl', 'boring', 'pogłębianie wsteczne'), ('hu', 'outside diameter', 'fejkör átmérő')):
            rows = termbase.language_rows(ROOT, lang)
            self.assertNotIn((term, word), {(r['term'], r['native_term']) for r in termbase.best_rows(rows)}, lang)
            self.assertNotIn((term, word), {(r['term'], r['native_term']) for r in rows}, lang)
            self.assertIn((lang, term, word), {(r['language'], r['term'], r['rejected_word']) for r in self.record})


if __name__ == '__main__':
    unittest.main()
