# Provenance: checks the shape of the shop-term glossary files in data/glossary (CamCraftLabs#593); our own code.
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import camcraft_terms  # noqa: E402
import termbase  # noqa: E402

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'glossary')
LANGS = 'de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg'.split()
# book-only languages: no IATE or TERMIUM coverage, so no <lang>.tsv; book and Wikidata rows only
BOOK_LANGS = LANGS + ['el', 'fa', 'he', 'id', 'th', 'vi']
WIKIDATA_FILE = re.compile(r'^([a-zA-Z]+(?:-CN)?)-wikidata\.tsv$')
WIKIDATA_SOURCE = re.compile(r'^wikidata Q\d+$')
CONF = {'high', 'medium', 'low', 'needs book source', 'no source found', 'keep-english'}
REVIEW_SOURCE = re.compile(r'^native review \d{4}-\d{2}-\d{2}$')
SOURCE = re.compile(r'^(IATE \d+|TERMIUM [A-Z]{1,2}-\d+)$')
# catalog files: <lang>-<project>.tsv, one row per term the catalog uses in the shop sense
CATALOG_FILE = re.compile(r'^([a-zA-Z-]+)-(solidcraft|camcraft)\.tsv$')
REVIEWED_CATALOGS = ['ja-solidcraft.tsv', 'zh-CN-solidcraft.tsv', 'ar-solidcraft.tsv', 'de-solidcraft.tsv',
                     'ko-solidcraft.tsv', 'zh-CN-camcraft.tsv']
APP_UI = 'app UI string'  # exact-match SolidCraft UI strings (solidcraft_ui_fill.py): CAD sense, not shop-reviewed
REVIEW_FILE = re.compile(r'^([a-zA-Z]+(?:-CN)?)-review\.tsv$')
REVIEW_STATUS = {'confirmed', 'reviewer-term', 'see-note', 'unsure', 'keep-english'}
CATALOG_SOURCE = {'solidcraft': re.compile(r'^SolidCraft assets/locales/[a-zA-Z-]+\.json@[0-9a-f]{7,12} \S.*$'),
                  'camcraft': re.compile(r'^CamCraft assets/i18n/zh-CN\.toml@[0-9a-f]{7,12} '
                                         r'(line \d+|term list \(lines \d+-\d+\))$')}
BOOK_FILE = re.compile(r'^([a-zA-Z]+(?:-CN)?)-books(?:-2)?\.tsv$')
VENDOR_FILE = re.compile(r'^([a-zA-Z]+(?:-CN)?)-vendor(-2)?\.tsv$')
# a vendor row's note starts with the place in the manual: section number, Q parameter (HEIDENHAIN), contents entry
# (Hypertherm) or, where no aligned place had the word, body text
SECTION = re.compile(r'^(§ \d+(\.\d+)*|Q\d+|contents entry \d+|body text)[;:]? ')
MAKER = re.compile(r'^(HAAS|HEIDENHAIN|SIEMENS|HYPERTHERM)-')
BOOK_SOURCE = re.compile(r'^([A-Z0-9][A-Z0-9-]*) (p\. \d+|pp\. \d+-\d+|PDF p\. \d+|p\. L 165/\d+)$')
PARTIAL = {'solidcraft': {'de', 'ko'}, 'camcraft': set()}  # partial catalogs: at most medium
# languages whose book rows all came with the second pass; sv and ro also have older rows, not read again for this rule
SECOND_PASS = 'hi id th he bg tr'.split()
# languages whose book rows all came with the third pass; their older termbase rows were not read again for this rule
THIRD_PASS = 'ar cs da el fa fi hu it ko no pl pt ru uk vi'.split()
PRODUCTS = ['machinability', 'moldability', 'make-parametric', 'nc2sc']
PRODUCT_DOMAINS = {'molding', 'casting', 'machining', 'tooling', 'workholding', 'sheet-metal', 'parameters',
                   'gcode', 'cam', 'cutting', 'edm'}
PRODUCT_COLUMNS = 'rank term risk domain meaning projects confused_with'.split()


def term_key(term):
    """Spaces, hyphens, case and a plural s do not make a new term."""
    return re.sub(r'[- ]', '', term.lower()).rstrip('s')


def rows(name):
    with open(os.path.join(ROOT, name), encoding='utf-8') as fh:
        lines = fh.read().splitlines()
    assert lines[0].startswith('# provenance:'), name + ': first line is the provenance comment'
    body = [l for l in lines if not l.startswith('#')]
    head = body[0].split('\t')
    return lines, [dict(zip(head, l.split('\t'))) for l in body[1:]]


def reviewed_translation(cell, reviews):
    """A dated native citation needs a matching, accepted reviewer term."""
    return bool(REVIEW_SOURCE.fullmatch(cell['source']) and any(
        r['term'] == cell['term'] and r['language'] == cell['language']
        and r['status'] == 'reviewer-term'
        and r['reviewer_term'] == cell['native_term'] for r in reviews))


def offered_rejects(rejected, offered):
    """Offered rows that give a rejected word for the same term and language, whatever their file, source, note or sense.
    The one exception is an app UI string: it says what SolidCraft shows, from its own catalog, and is marked so."""
    bad = {(c['language'], c['term'], c['rejected_word'].strip().lower()) for c in rejected}
    return [r for r in offered if r['confidence'] != APP_UI and any(
        (r['language'], r['term'], word.strip().lower()) in bad
        for word in [r['native_term']] + r['native_term'].split(' / '))]


def denies_sense(row):
    """The row's own note says that the word is not the wanted sense (`..., not a lead-in move`)."""
    return row['confidence'] != APP_UI and bool(re.search(r'\bnot (a|an|the) ', row['note']))


def note_is_not_a_pass_note(row):
    """Two kinds of row may say `not the ...`. An agent row (#756) tells its word from a neighbour's. A catalog row that
    the cross-check marked keeps the app's word, because another word would misquote the app (593-glossary-xcheck.md)."""
    return row['origin'] == 'agent' or (row['origin'] in ('solidcraft', 'camcraft')
                                        and 'x-check 2026-12-19:' in row['note'])


class GlossaryFiles(unittest.TestCase):
    def test_files_stay_under_400_lines(self):
        names = [os.path.relpath(os.path.join(d, n), ROOT) for d, _, files in os.walk(ROOT) for n in files]
        for name in names:
            with open(os.path.join(ROOT, name), encoding='utf-8') as fh:
                self.assertLess(len(fh.read().splitlines()), 400, name)

    def test_terms_are_ranked_and_unique(self):
        _, terms = rows('terms.tsv')
        self.assertEqual(len(terms), 300)
        self.assertEqual([int(t['rank']) for t in terms], list(range(1, 301)))
        self.assertEqual(len({t['term'].lower() for t in terms}), 300)
        for t in terms:
            self.assertIn(t['risk'], {'high', 'medium', 'low'})
            self.assertTrue(t['meaning'])
            self.assertEqual(int(t['total_strings']), int(t['camcraft_strings']) + int(t['solidcraft_strings']))

    def test_product_terms_have_the_fields_and_add_no_duplicate(self):
        lines, terms = rows('terms-products.tsv')
        body = [l.split('\t') for l in lines if not l.startswith('#')]
        self.assertEqual(body[0], PRODUCT_COLUMNS)
        for cells in body[1:]:
            self.assertEqual(len(cells), len(PRODUCT_COLUMNS), cells)
        old = rows('terms.tsv')[1] + rows('terms-more.tsv')[1]
        first = int(old[-1]['rank']) + 1
        self.assertEqual([int(t['rank']) for t in terms], list(range(first, first + len(terms))))
        keys = [term_key(t['term']) for t in terms]
        taken = {term_key(t['term']) for t in old}  # the old files have their own plural pairs (jaw, jaws)
        self.assertEqual(sorted({k for k in keys if keys.count(k) > 1 or k in taken}), [])
        for t in terms:
            self.assertTrue(t['meaning'], t['term'])
            self.assertIn(t['domain'], PRODUCT_DOMAINS, t['term'])
            used = t['projects'].split('+')
            self.assertEqual(used, [p for p in PRODUCTS if p in used], t['term'] + ': known products, in order')
            self.assertIn(t['risk'], {'high', 'medium'}, t['term'])
            self.assertEqual(t['risk'] == 'high', bool(t['confused_with']),
                             t['term'] + ': high risk names what it is confused with')

    def test_each_language_has_every_term_with_a_source_or_a_reason(self):
        _, terms = rows('terms.tsv')
        order = [t['term'] for t in terms]
        for lg in LANGS:
            _, cells = rows(lg + '.tsv')
            self.assertEqual([c['term'] for c in cells], order, lg)
            review_path = lg + '-review.tsv'
            reviews = rows(review_path)[1] if os.path.exists(os.path.join(ROOT, review_path)) else []
            for c in cells:
                self.assertEqual(c['language'], lg)
                self.assertIn(c['confidence'], CONF, lg)
                if c['confidence'] == 'keep-english':
                    self.assertEqual(c['native_term'], c['term'], lg)
                    self.assertRegex(c['source'], REVIEW_SOURCE, lg)
                elif c['native_term']:
                    self.assertTrue(SOURCE.fullmatch(c['source']) or reviewed_translation(c, reviews),
                                    lg + ': translation needs a termbase or matching native review')
                    self.assertIn(c['confidence'], {'high', 'medium', 'low'}, lg)
                else:
                    self.assertEqual(c['source'], '', lg)
                    self.assertIn(c['confidence'], {'needs book source', 'no source found'}, lg)
                    self.assertTrue(c['note'], lg + ': an empty cell says why')

    def test_native_translation_requires_matching_evidence(self):
        cell = dict(term='setup', language='ro', native_term='amplasare',
                    source='native review 2026-12-17')
        evidence = dict(term='setup', language='ro', reviewer_term='amplasare',
                        status='reviewer-term')
        self.assertTrue(reviewed_translation(cell, [evidence]))
        self.assertFalse(reviewed_translation(cell, []))
        for field, value in [('term', 'offset'), ('language', 'fr'),
                             ('reviewer_term', 'other'), ('status', 'keep-english')]:
            self.assertFalse(reviewed_translation(cell, [dict(evidence, **{field: value})]))
        self.assertFalse(reviewed_translation(dict(cell, source='native review unknown'), [evidence]))

    def test_catalog_files_cite_one_message_per_native_term(self):
        terms = rows('terms.tsv')[1] + rows('terms-more.tsv')[1]
        rank = {t['term']: t['rank'] for t in terms}
        names = [n for n in os.listdir(ROOT) if CATALOG_FILE.match(n)]
        self.assertTrue(set(REVIEWED_CATALOGS) <= set(names))
        for name in names:
            lg, proj = CATALOG_FILE.match(name).groups()
            _, cells = rows(name)
            self.assertTrue(cells, name)
            self.assertEqual(len({c['term'] for c in cells}), len(cells), name + ': one row per term')
            self.assertEqual([c['term'] for c in cells], [t['term'] for t in terms if t['term'] in
                                                          {c['term'] for c in cells}], name + ': rank order')
            for c in cells:
                self.assertEqual((c['language'], c['rank']), (lg, rank[c['term']]), name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 40, name + ': a term, not a message')
                self.assertRegex(c['source'], CATALOG_SOURCE[proj], name)
                if c['confidence'] == APP_UI:  # an exact-match UI string, never a reviewed pick
                    self.assertEqual(proj, 'solidcraft', name)
                    self.assertTrue(c['note'].startswith('CAD sense; not shop-reviewed'), name + ' ' + c['term'])
                    continue
                self.assertIn(name, REVIEWED_CATALOGS, name + ' ' + c['term'])
                allowed = {'medium'} if lg in PARTIAL[proj] else {'high', 'medium'}
                self.assertIn(c['confidence'], allowed, name + ' ' + c['term'])

    def test_native_reviews_record_a_verdict_per_term(self):
        terms = rows('terms.tsv')[1] + rows('terms-more.tsv')[1]
        rank = {t['term']: t['rank'] for t in terms}
        names = [n for n in os.listdir(ROOT) if REVIEW_FILE.match(n)]
        self.assertTrue(names)
        for name in names:
            lg = REVIEW_FILE.match(name).group(1)
            _, cells = rows(name)
            lang = rows(lg + '.tsv')[1] if os.path.exists(os.path.join(ROOT, lg + '.tsv')) else []  # el: books only
            kept = {c['term'] for c in lang if c['confidence'] == 'keep-english'}
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), name)
            for c in cells:
                self.assertEqual((c['language'], c['rank']), (lg, rank[c['term']]), name)
                self.assertIn(c['status'], REVIEW_STATUS, name + ' ' + c['term'])
                self.assertTrue(c['verdict'], name + ' ' + c['term'])
                if c['status'] == 'reviewer-term':
                    self.assertTrue(c['reviewer_term'], name + ' ' + c['term'])
                if c['status'] == 'see-note':
                    self.assertTrue(c['note'], name + ' ' + c['term'])
            self.assertEqual({c['term'] for c in cells if c['status'] == 'keep-english'}, kept, name)

    def test_book_files_cite_a_listed_source_and_page(self):
        _, terms = rows('terms.tsv')
        rank = {t['term']: t['rank'] for t in terms}
        _, sources = rows('book-sources.tsv')
        ids = {s['id'] for s in sources}
        for s in sources:
            self.assertIn(s['kind'], {'dictionary', 'book', 'manual', 'regulation'}, s['id'])
            self.assertTrue(s['citation'] and '/Users/' not in s['citation'], s['id'])
        names = [n for n in os.listdir(ROOT) if BOOK_FILE.match(n)]
        self.assertTrue(names)
        for name in names:
            lg = BOOK_FILE.match(name).group(1)
            self.assertIn(lg, BOOK_LANGS, name)
            _, cells = rows(name)
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), name)
            for c in cells:
                self.assertEqual((c['language'], c['rank']), (lg, rank[c['term']]), name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, name + ': a term, not a text')
                m = BOOK_SOURCE.match(c['source'])
                self.assertTrue(m, name + ' ' + c['source'])
                self.assertIn(m.group(1), ids, name)
                self.assertIn(c['confidence'], {'high', 'medium', 'low'}, name + ' ' + c['term'])

    def test_rejected_senses_never_reach_a_translator(self):
        """A rejected word is cited, and neither lookup nor export offers it for that term."""
        rank = {t['term']: t['rank'] for t in rows('terms.tsv')[1]}
        ids = {s['id'] for s in rows('book-sources.tsv')[1]}
        _, cells = rows('rejected-senses.tsv')
        self.assertTrue(cells)
        for c in cells:
            name = c['language'] + ' ' + c['sense_wanted'] + ' ' + c['rejected_word']
            self.assertIn(c['language'], BOOK_LANGS, name)
            self.assertEqual(c['rank'], rank[c['term']], name)
            m = BOOK_SOURCE.match(c['source'])
            self.assertTrue(m and m.group(1) in ids or WIKIDATA_SOURCE.match(c['source']), name)
            self.assertTrue(c['rejected_word'] and c['actual_sense'], name)
        offered = [r for lg in sorted({c['language'] for c in cells}) for r in termbase.language_rows(ROOT, lg)]
        self.assertEqual(offered_rejects(cells, offered), [])

    def test_no_new_row_denies_the_sense_it_is_offered_for(self):
        """A note may name a near sense; one that says `not a ...` describes a word for rejected-senses.tsv."""
        denied = [(r['language'], r['term'], r['native_term']) for lg in SECOND_PASS + THIRD_PASS
                  for r in termbase.language_rows(ROOT, lg)
                  if denies_sense(r) and not note_is_not_a_pass_note(r)
                  and not (lg in THIRD_PASS and r['origin'] == 'termbase')]
        self.assertEqual(denied, [])
        xcheck = "x-check 2026-12-19: 'welds', not the welded frame"
        for origin, note, skipped in (('agent', 'in a hole; not the height', True), ('solidcraft', xcheck, True),
                                      ('solidcraft', 'burr, not the operation', False), ('books', xcheck, False),
                                      ('wikidata', xcheck, False)):
            self.assertEqual(note_is_not_a_pass_note({'origin': origin, 'note': note}), skipped, (origin, note))
        for note in ('sense: a drilling cycle, not a lead-in move', 'label of burr, not the operation'):
            self.assertTrue(denies_sense({'confidence': 'low', 'note': note}), note)
        for note, conf in (('sense: clamping', 'low'), ('CAD sense; not shop-reviewed', APP_UI), ('', 'low')):
            self.assertFalse(denies_sense({'confidence': conf, 'note': note}), note)

    def test_a_low_row_of_these_passes_says_why_and_is_not_proposed(self):
        """A bare pass note does not tell a reader why the row is low, and a doubted word never reaches a patch."""
        low = [(lg, c) for lg in SECOND_PASS + THIRD_PASS for c in rows(lg + '-books.tsv')[1]
               if c['confidence'] == 'low']
        self.assertTrue(low)
        for lg, c in low:
            why = re.sub(r'(first|second|third) pass 2026-12-19', '', c['note']).strip('; ')
            self.assertTrue(why, lg + ' ' + c['term'])
        # the cited sources may name only the curve, the sense rejected for cs, he and id
        for lg in 'bg th tr ar el fa hu no pl ru uk vi'.split():
            self.assertNotIn('helix', camcraft_terms.resolve(ROOT, lg), lg)

    def test_a_rejected_word_is_caught_in_any_file_with_any_note(self):
        _, cells = rows('rejected-senses.tsv')
        c = cells[0]
        back = dict(language=c['language'], term=c['term'], native_term=c['rejected_word'], source=c['source'],
                    confidence='low', origin='books', note='reviewed replacement')
        for change in ({}, {'confidence': 'medium'}, {'note': ''}, {'origin': 'wikidata', 'source': 'wikidata Q1'},
                       {'native_term': 'x / ' + c['rejected_word'].upper()}):
            self.assertEqual(len(offered_rejects(cells, [dict(back, **change)])), 1, change)
        for change in ({'native_term': 'another word'}, {'term': 'another term'}, {'confidence': APP_UI}):
            self.assertEqual(offered_rejects(cells, [dict(back, **change)]), [], change)

    def test_vendor_files_cite_a_manual_section_and_page(self):
        rank = {t['term']: t['rank'] for name in ('terms.tsv', 'terms-more.tsv') for t in rows(name)[1]}
        kinds = {s['id']: s['kind'] for name in ('book-sources.tsv', 'vendor-sources.tsv') for s in rows(name)[1]}
        names = [n for n in os.listdir(ROOT) if VENDOR_FILE.match(n)]
        self.assertTrue(names)
        for name in names:
            lg = VENDOR_FILE.match(name).group(1)
            self.assertIn(lg, BOOK_LANGS, name)
            _, cells = rows(name)
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), name)
            for c in cells:
                self.assertEqual((c['language'], c['rank']), (lg, rank[c['term']]), name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, name + ': a term, not a text')
                m = BOOK_SOURCE.match(c['source'])
                self.assertTrue(m and kinds.get(m.group(1)) == 'manual', name + ' ' + c['source'])
                self.assertIn(c['confidence'], termbase.CONFIDENCE, name + ' ' + c['term'])
                self.assertRegex(c['note'], SECTION, name + ' ' + c['term'])

    def test_a_machine_made_translation_stays_low_and_high_needs_two_sources(self):
        """Haas rows (machine-made) are always low. A pass-4 row is high only when a second, independent source
        agrees: a row of another maker in the same file with the same word, or a source named in `agrees with`."""
        for name in [n for n in os.listdir(ROOT) if VENDOR_FILE.match(n)]:
            _, cells = rows(name)
            for c in cells:
                maker = MAKER.match(c['source'])
                self.assertTrue(maker, name + ' ' + c['source'])
                if maker.group(1) == 'HAAS':
                    self.assertEqual(c['confidence'], 'low', name + ' ' + c['term'])
                    continue
                self.assertTrue(VENDOR_FILE.match(name).group(2), name + ': pass-4 makers go in <lang>-vendor-2.tsv')
                if c['confidence'] != 'high':
                    continue
                others = {MAKER.match(o['source']).group(1) for o in cells if o['term'] == c['term']
                          and o['native_term'].lower() == c['native_term'].lower() and o['confidence'] != 'low'}
                self.assertTrue(len(others) >= 2 or 'agrees with ' in c['note'], name + ' ' + c['term'])

    def test_wikidata_files_cite_an_item_and_stay_low(self):
        _, terms = rows('terms.tsv')
        rank = {t['term']: t['rank'] for t in terms}
        names = [n for n in os.listdir(ROOT) if WIKIDATA_FILE.match(n)]
        self.assertTrue(names)
        for name in names:
            lg = WIKIDATA_FILE.match(name).group(1)
            self.assertIn(lg, BOOK_LANGS, name)
            _, cells = rows(name)
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), name)
            for c in cells:
                self.assertEqual((c['language'], c['rank']), (lg, rank[c['term']]), name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, name + ': a label, not a text')
                self.assertRegex(c['source'], WIKIDATA_SOURCE, name)
                self.assertEqual(c['confidence'], 'low', name + ' ' + c['term'])
                self.assertTrue(c['note'], name + ': the note names the item sense')

    def test_reviewed_entries_name_a_term_of_the_list(self):
        terms = set()
        for name in ('terms.tsv', 'terms-more.tsv'):
            terms |= {t['term'].lower() for t in rows(name)[1]}
        with open(os.path.join(ROOT, 'reviewed-entries.tsv'), encoding='utf-8') as fh:
            for line in fh.read().splitlines():
                if line.startswith('#'):
                    continue
                cells = line.split('\t')
                self.assertTrue(cells[0].lower() in terms, 'not a listed term: ' + line)
                self.assertRegex(cells[1], r'^(I\d+|T[A-Z]{1,2}-\d+)$', line)


if __name__ == '__main__':
    unittest.main()
