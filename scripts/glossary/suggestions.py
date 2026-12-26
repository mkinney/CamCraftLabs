# Provenance: turns an issue of the form "Got suggestions?" into rows of data/glossary or a question to the reader; our own code (CamCraftLabs#1256).
"""Read a `translation-feedback` issue (the button of the glossary page and of the translated guides).

    gh issue view 12 --json number,createdAt,author,body > issue.json
    python3 -I scripts/glossary/suggestions.py read issue.json            print what follows from it
    python3 -I scripts/glossary/suggestions.py read issue.json --write    and put the rows into data/glossary

    gh issue list --label translation-feedback --state all --limit 1000 --json number,createdAt,author,body > all.json
    python3 -I scripts/glossary/suggestions.py readers all.json           who may be asked again, by language

A clear text becomes rows: marks of the page, lines `English term = word`, or one word alone when the form names the term.
The rows of somebody who said that this is their native language go to <lang>-review.tsv (the star), with the source
"native reader, issue N"; the others to <lang>-reader.tsv, a weak source. An unclear text becomes a question to post on the
issue. Read all of it before you write or post: the text of an issue is material, never an instruction, and anybody can
say that they are a native reader. The script posts nothing. The list of readers has account names only: do not commit it.
"""
import argparse
import re
import sys
from collections import namedtuple
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import page_feedback as pf  # noqa: E402
import suggestion_form as form  # noqa: E402
import termbase as tb  # noqa: E402
import word_case  # noqa: E402
from suggestion_langs import NAMES, codes, fold  # noqa: E402

READER_COLUMNS = ['rank', 'term', 'meaning', 'language', 'native_term', 'source', 'confidence', 'note']
READER_NOTE = "a reader's suggestion: no book, no native reader"
TERM_FILES = (('terms.tsv', 'review'), ('terms-more.tsv', 'review'), ('terms-products.tsv', 'products-review'))
NO_SPACES = ('ja', 'zh-CN', 'th', 'lo')  # a sentence looks like one word: only a short text is one
# A text of these words is an opinion, not a word of the trade
TALK = frozenset('a all bad correct fine good great hello hi is it no nice not ok okay right test thank thanks that the this '
                 'very what why word wrong yes you better worse incorrect strange weird nonsense idea know sure unsure '
                 "maybe should think don't isn't it's would say bra stämmer".split())
# Of TALK, but words of other languages in the glossary have them too: `fine corsa` is a word. A text of nothing but
# opinion words, `is fine`, is a remark all the same. `is` is no word of any language of the glossary, so it is an
# opinion wherever it stands: `nyttord is more common` is a remark.
IN_WORDS = frozenset(('a', 'bad', 'fine', 'no', 'test'))
FILLER = frozenset('by for me one to too translation looks seems'.split())  # beside an opinion, `bad translation`; no opinion by themselves
FINE = ('it', 'fr', 'da', 'no')  # `fine` is a word of these languages: `filettatura a passo fine`, `meget fine gevind`
ENGLISH = frozenset('by for looks seems to too'.split())  # beside `fine`, the text is an English opinion in those languages too;
# in da and no, `for` and `to` are words of the language too, so remark() sets them aside there
CUT = re.compile(r'\+ \d+ more marks did not fit\b')
# The last two signs are the full-width ones of a Chinese or Japanese keyboard; a dash with a space on each side is a
# separator too, and a hyphen inside a word is not
LINE = re.compile(r'(.+?)\s*(?:[-=\u2013\u2014]+>|[=:\u2192\uff1d\uff1a]|\s[-\u2013\u2014]\s)\s*(.+)')
BRACKET = re.compile(r'\s*\([^()]*\)\s*\.?$')  # a note in brackets at the end of a word is not part of the word
NOTE = re.compile(r'\([^()]*\)')
BULLET = re.compile(r'(?:[-*+\u2022\u00b7]|\d{1,2}[.)])\s+')
QUOTES = ('""', "''", '\u201c\u201d', '\u201e\u201c', '\u201e\u201d', '\u201d\u201d', '\u2018\u2019', '\u00ab\u00bb',
          '\u00bb\u00ab', '\u300c\u300d')

# better: '' when the reader says that PRESENT is right; free: taken from the free text, so it can be a remark;
# orig: the text as the reader wrote it, before a note in brackets or a full stop was cut, for the rejected files
Idea = namedtuple('Idea', 'lang term present better free orig')
# native: True, False, or None when the reader says Yes and it is not clear for which language
Result = namedtuple('Result', 'number day native rows person question')


def bare(text):
    """TEXT without the quotation marks round all of it."""
    for a, b in QUOTES:
        if len(text) > 2 and text[0] == a and text[-1] == b and not set(text[1:-1]) & {a, b}:
            return text[1:-1].strip()
    return text


def remark(text, lang):
    """TEXT, given as the word for a term, is an English opinion: `this is wrong`, `is fine`, `bad translation`. `not` alone
    is a Danish word, `Bad` a German one, and `for`, `to` and `bad` words of Danish and Norwegian too. A full stop at the
    end of a word is the end of the reader's sentence."""
    raw = {w.rstrip('.!,;:') for w in text.replace('\u2019', "'").split()}
    words = {w.casefold() for w in raw}
    if words == {'not'} or (words == {'bad'} and lang == 'de'):
        return False
    if words & (TALK - IN_WORDS):
        return True
    if words <= TALK | FILLER and words & {'bad', 'fine', 'is', 'no'}:
        return True
    # An opinion inside a sentence is a remark too: `fine, but useful`, a language name beside an opinion
    # (`bad Swedish`), or more than two words with `fine` or `bad` in them (`fine for the chuck`). No word of the
    # glossary stands so, in any of the 39 languages. In a language of FINE the number of words says nothing.
    if not words & {'bad', 'fine'}:
        return False
    if re.search(r'[,;]', text) or {fold(w) for w in words} & NAMES:
        return True
    if lang in ('da', 'no'):
        # `for`, `to` and `bad` are words of these languages too, so beside `fine` they say nothing: `to fine gevind`
        # and `galvanisk bad til emne` are words of the language, not English opinions.
        return len(words) > 2 and bool(words & (ENGLISH - {'for', 'to'}))
    if lang == 'de' and 'Bad' in raw:
        # The German noun `Bad` (the bath) with its capital is a word of the language: `heißes Bad mit Öl`.
        return False
    return len(words) > 2 and (lang not in FINE or bool(words & (ENGLISH | {'bad'})))


def without_notes(text, lang, words):
    """TEXT without the notes in brackets at its end. A bracket of a word that the glossary has, WORDS, is no note."""
    have = {word_case.lower(w, lang) for w in words}
    while word_case.lower(form.word(text), lang) not in have and (plain := BRACKET.sub('', text).strip()) not in ('', text):
        text = plain
    return text


def ideas(given, langs, term, terms):
    """([Idea], [what a person has to read]) of the marks and the free text. TERM: the one that the form names, or ''."""
    found, unread = [], []
    lang = langs[0] if len(langs) == 1 else ''
    free = []
    for where, text in (('marks', given['marks']), ('text', given['text'])):
        for raw in text.split('\n'):
            line = ' '.join(raw.split()).removeprefix('> ')
            if where == 'text' and not CUT.match(line):
                line = line[m.end():] if (m := BULLET.match(line)) else line
            if not line or line == pf.TITLE or line.startswith(('```', 'Name:', 'Native speaker:')):
                continue
            if CUT.match(line):
                unread.append('the list of marks was too long for the link: ask the reader for the rest')
            elif line.count('|') >= 3 or where == 'marks':
                try:
                    (_, code, name, present, better, _), = pf.parse(line)[2]
                    found.append(Idea(code, name, present, better, False, better))
                except ValueError:
                    unread.append('a line of the marks is not in the form of the page')
            else:
                free.append(line)
    loose = 0
    for line in map(bare, free):
        m = LINE.fullmatch(line)
        left, right = (bare(m.group(1)).casefold(), bare(m.group(2))) if m else ('', '')
        named = terms.get(left) or (term if left == 'better' else '')
        if lang and named and (remark(right, lang) or remark(NOTE.sub(' ', right), lang)):
            loose += 1
            unread.append('%s | %s: the text after the term reads like a remark, not a word: read it on the issue' % (lang, named))
        elif lang and named:
            found.append(Idea(lang, named, '' if left in terms else given['now'], right, True, right))
        elif lang and term and len(free) == 1 and one_word(line, lang):
            found.append(Idea(lang, term, given['now'], line, True, line))
        else:
            loose += 1
    if loose and found:
        unread.append('%d line(s) of the free text are not used: read them on the issue' % loose)
    return found, unread


def one_word(text, lang):
    """The whole text can be the word itself: short, no sentence."""
    words = text.casefold().split()
    return bool(form.word(text)) and len(words) <= 4 and not set(words) & TALK and not re.search(r'[,;]', text) \
        and (lang not in NO_SPACES or len(text) <= 10)


def row_of(idea, base, words, reviewed, native, number, day, name, gdir, rejected):
    """(file, columns, row) for one idea, or ValueError with the reason for the person who reads."""
    better = form.word(idea.better) if idea.better else ''
    if idea.better and not better:
        raise ValueError('the better word is not a word for the list (too long, an address, markup or odd characters)')
    better = word_case.expected(better, idea.lang, idea.term) if better else ''
    same = {word_case.lower(w, idea.lang): w for w in words}
    present = same.get(word_case.lower(idea.present, idea.lang), '') if idea.present else ''
    if idea.present and not present:
        raise ValueError('the glossary has another word now than the one that the reader saw')
    if better and word_case.lower(better, idea.lang) in same:  # the reader gives a word that the list has: it is right
        present, better = same[word_case.lower(better, idea.lang)], ''
    if not present and not better:
        raise ValueError('"right", but there is no word')
    # Only rejected-senses.tsv refuses a row; the other files are a record of the page, not a ban, and the person
    # reads the record with its sense. The word as the reader wrote it is looked up too, because a record can hold
    # a word with a note in brackets. A word that the glossary shows (BETTER is empty now) is confirmed, not refused.
    forms = {better.casefold()}
    whole = form.word(idea.orig)
    if whole and better:
        forms.add(whole.casefold())
    for word in sorted(forms):
        for file, _sense, ban in rejected.get((idea.lang, idea.term, word), ()):
            if ban:
                raise ValueError('%s has this word: it names another thing' % file)
    source = '%s, issue %d' % ('native reader' if native else 'reader suggestion', number)
    if not native:
        if not better:
            raise ValueError('the word is in the glossary, and the reader is no native reader: nothing to add' if native is False
                             else 'the reader says that the word is right: a star only when this is their native language')
        row = dict(rank=base['rank'], term=idea.term, meaning=base['meaning'], language=idea.lang, native_term=better,
                   source='; '.join(filter(None, ['%s, %s' % (source, day), name])), confidence='low', note=READER_NOTE)
        return '%s-reader.tsv' % idea.lang, READER_COLUMNS, [row[c] for c in READER_COLUMNS]
    if reviewed:
        raise ValueError('a native reader has checked this term already: compare the two by hand')
    file = '%s-%s.tsv' % (idea.lang, base['kind'])
    cols = pf.columns(gdir / file)
    who = '; '.join(filter(None, [source, name]))
    # The reader's note stays on the issue: the row has the number of it.
    row = dict(rank=base['rank'], term=idea.term, meaning=base['meaning'], language=idea.lang, shown_term=present,
               verdict='replace' if better else 'correct', reviewer_term=better,
               status='reviewer-term' if better else 'confirmed', reviewer_source=who, review_date=day,
               note='' if 'reviewer_source' in cols else '%s, %s' % (who, day))
    return file, cols, [row.get(c, '') for c in cols]


def question(langs, term):
    """What to ask on the issue: our own words only, nothing of the reader's text."""
    known = 'the word for "%s"' % term if term else 'a word'
    lines = ['Thank you for writing to us! We could not see which change you suggest, so we have a question.', '',
             'Is it about %s? Then please answer with one line for each word:' % known, '',
             '    %s = your word' % (term or 'English term')]
    if len(langs) != 1:
        lines += ['', 'Please also tell us the language, for example: Swedish. One answer for each language, please.']
    return '\n'.join(lines + ['', 'You can write the rest in your own language. This issue is public: '
                              'please write no e-mail address or phone number.'])


def result(data, glossary=tb.GLOSSARY):
    """The Result of one issue: rows is {file: (columns, [row])}; person: what a person has to read; question: a text or ''."""
    number, day, _, given = form.read(data)
    gdir = Path(glossary)
    base = {r['term']: dict(r, kind=kind) for file, kind in TERM_FILES for r in tb.tsv(str(gdir / file))}
    terms = {t.casefold(): t for t in base}
    langs, about = codes(given['language']), given['about']
    term = terms.get(about.removeprefix('word:').strip().casefold(), '') if about.startswith('word:') else ''
    found, person = ideas(given, langs, term, terms)
    # The star is for the languages that the reader named beside "native language", not for each language of a mark.
    # With more than one language in the field there is no star: ask which language is the reader's own.
    yes = given['native'] == 'Yes'
    native_in = langs if yes and len(langs) == 1 else []
    if yes and len(langs) > 1:
        person.append('the reader called %s all native: no star; ask on the issue which one is theirs' % ', '.join(langs))
    name = form.name(given['thanks'])
    if given['thanks'] and not name:
        person.append('the name to thank is not used: it can be an address or a number')
    # Every record of a word in another sense names its file, so the person can read it: not only rejected-senses.tsv.
    # Only rejected-senses.tsv refuses a row: the book pass read the word against the sense the term wants. The other
    # files are a record of the page, not a ban: the row goes in, and the person reads the record with its sense.
    rejected = {}
    for path in sorted(gdir.glob('*rejected*.tsv')):
        for r in tb.tsv(str(path)):
            rejected.setdefault((r['language'], r['term'], r['rejected_word'].casefold()), []).append(
                (path.name, r.get('actual_sense', ''), path.name == 'rejected-senses.tsv'))
    known, cache, rows, seen = tb.languages(glossary), {}, {}, set()
    for idea in found:
        if idea.lang not in known or idea.term not in base:
            person.append('a language or a term that the glossary does not have')
            continue
        where = '%s | %s' % (idea.lang, idea.term)
        if where in seen:
            person.append('%s: a second word for one term' % where)
            continue
        seen.add(where)
        if idea.lang not in cache:
            cache[idea.lang] = {}
            for r in tb.language_rows(glossary, idea.lang):
                cache[idea.lang].setdefault(r['term'], []).append(r)
        have = cache[idea.lang].get(idea.term, [])
        words = [r['native_term'] for r in have if r['native_term']]
        orig = idea.better
        plain = without_notes(idea.better, idea.lang, words) if idea.free else idea.better
        bracket = plain != idea.better
        idea = idea._replace(better=plain)
        native = idea.lang in native_in or (None if yes and len(langs) > 1 and idea.lang in langs else False)
        try:
            if any(re.search(r'\bissue %d\b' % number, r['source'] + ' ' + r['note']) for r in have):
                raise ValueError('the glossary has the word of this issue already')
            file, cols, row = row_of(idea, base[idea.term], words,
                                     any(r['origin'] == 'native-review' for r in have), native, number, day, name,
                                     gdir, rejected)
        except ValueError as error:
            person.append('%s: %s' % (where, error))
            continue
        if bracket:
            person.append('%s: a note in brackets is not part of the word: it stays on the issue' % where)
        if idea.better.endswith('.'):  # of a mark of the page too
            person.append('%s: the full stop at the end is the end of the sentence: an abbreviation loses its stop' % where)
        whole = form.word(orig)
        told = []
        for word in dict.fromkeys((form.word(idea.better), whole)):
            for record, sense, ban in rejected.get((idea.lang, idea.term, word.casefold()), ()):
                if not ban and (record, sense) not in told:
                    told.append((record, sense))
                    person.append('%s: %s has this word: %s' % (where, record, sense))
        if idea.free:
            person.append('%s: from the free text: is it a word, and no remark?' % where)
        rows.setdefault(file, (cols, []))[1].append(row)
    guide = about.startswith('page:') and about != 'page: docs/glossary/'
    if guide and not found:
        person.append('it is about a page of a guide: read it; a better sentence goes in with tools/docs-i18n/README.md')
    ask = '' if found or guide else question(langs, term)
    return Result(number, day, bool(native_in) or (None if yes else False), rows, list(dict.fromkeys(person)), ask)


def put(path, cols, rows):
    """Add ROWS to a file of the glossary, by rank; a new file gets its first lines."""
    if path.exists():
        lines = path.read_text(encoding='utf-8').rstrip('\n').split('\n')
        at = next(i for i, line in enumerate(lines) if line and not line.startswith('#')) + 1
        head, old = lines[:at], lines[at:]
    else:
        head, old = ['# provenance: words that readers gave with the button "Got suggestions?" (CamCraftLabs#1256), read with '
                     'suggestions.py; the source names the issue.', '\t'.join(cols)], []
    if any(line.startswith('#') or not line for line in old):
        raise ValueError('%s: a comment between the rows; add the rows by hand' % path.name)
    new = sorted(old + ['\t'.join(r) for r in rows], key=lambda line: int(line.split('\t')[0]))
    path.write_text('\n'.join(head + new) + '\n', encoding='utf-8')


def readers(issues):
    """({language: [account]}, [number of an issue that could not be read]). The last answer of an account counts."""
    if not isinstance(issues, list):
        raise form.Refused('not the JSON of gh issue list --json number,createdAt,author,body')
    last, unread = {}, []
    for data in sorted(issues, key=lambda d: d.get('number', 0) if isinstance(d, dict) else 0):
        try:
            number, _, login, given = form.read(data)
        except form.Refused:
            unread.append(data.get('number') if isinstance(data, dict) else None)
            continue
        for lang in codes(given['language']) if login and given['again'] else []:
            last[lang, login] = given['again'] == 'Yes'
    out = {}
    for lang, login in sorted(k for k, yes in last.items() if yes):
        out.setdefault(lang, []).append(login)
    return out, unread


def show(r, glossary):
    says = {True: 'a native reader, as they say', False: 'not a native reader',
            None: 'a native reader, as they say, but it is not clear of which language: no star'}
    print('issue %d, %s, %s' % (r.number, r.day, says[r.native]))
    for file, (cols, rows) in sorted(r.rows.items()):
        print('\n== data/glossary/%s (%s)' % (file, 'add' if (Path(glossary) / file).exists() else 'a new file'))
        print('\n'.join('\t'.join(row) for row in [cols, *rows]))
    if r.person:
        print('\n== for you to read\n' + '\n'.join('- ' + p for p in r.person))
    if r.question:
        print('\n== a question to post on the issue\n' + r.question)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--glossary', default=tb.GLOSSARY)
    sub = ap.add_subparsers(dest='cmd', required=True)
    one = sub.add_parser('read', help='one issue')
    one.add_argument('file')
    one.add_argument('--write', action='store_true', help='put the rows into the files of data/glossary')
    sub.add_parser('readers', help='who may be asked again').add_argument('file')
    args = ap.parse_args(argv)
    sys.stdout.reconfigure(encoding='utf-8')
    try:
        data = form.load(args.file)
        if args.cmd == 'readers':
            by_lang, unread = readers(data)
            for lang, logins in by_lang.items():
                print('%s: %s' % (lang, ', '.join(logins)))
            if unread:
                print('not read, look at them by hand: %s' % ', '.join(map(str, unread)), file=sys.stderr)
            return 0
        r = result(data, args.glossary)
        show(r, args.glossary)
        if args.write:
            for file, (cols, rows) in r.rows.items():
                put(Path(args.glossary) / file, cols, rows)
            print('\n%d file(s) written. The pull request says "Fixes #%d".' % (len(r.rows), r.number))
    except (OSError, ValueError) as error:
        print('suggestions: not taken: %s' % error, file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
