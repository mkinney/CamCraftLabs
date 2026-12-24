# Provenance: the capitals of the glossary words, as in a dictionary, by the rules of each language in data/glossary/capitals.md; our own code (CamCraftLabs#1247).
"""A word of data/glossary stands as it stands inside a sentence: lower case, except the German nouns and KEEP.

    python3 -I scripts/glossary/word_case.py check               name each word with a capital that no rule allows
    python3 -I scripts/glossary/word_case.py fix                 write the words as `check` wants them
    python3 -I scripts/glossary/word_case.py compare origin/main  show that only capitals differ from a commit
"""
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase as tb  # noqa: E402

CELLS = ('native_term', 'shown_term', 'reviewer_term')  # the cells that hold a word of the language; a note is a quote
# The exceptions: abbreviations and codes, then what comes from a name (Shore, Morse) as its languages write it.
KEEP = frozenset('BOM CAM CN CNC EDM ER GD GPS HSS KE MKR NC PDF RPM WCS XY СОЖ ЧПК ЧПУ '
                 'D G R T Z Т '  # 2D, G-code, corner R, T-slot (Latin and Cyrillic), constant Z
                 'Morse Shore Шор Шором Шору'.split())
# A run of letters of a script with capitals: not Thai, Lao, kana, Chinese or Korean, so 「T溝」 gives T.
TOKEN = re.compile(r'[^\W\d_\u0e00-\u0eff\u3040-\u30ff\u3400-\u9fff\uac00-\ud7af]+')

# German. An infinitive is a noun with a capital when it names the operation (das Schruppen), and a verb without one
# for a term whose meaning is "to do ...": these.
DE_VERB_TERMS = frozenset(('bore', 'cure', 'demold', 'extrude', 'flip', 'index', 'mill', 'nest', 'orbit', 'quench',
                           're-clamp', 'revolve', 'split', 'trim', 'unfold'))
DE_INFINITIVE = re.compile(r'[a-zäöüß]+(?:en|eln|ern)')
DE_ADJECTIVE = re.compile(r'[a-zäöüß]+(?:(?<!t)isch|end|ig|lich|sam|(?<!mater)ial)')  # not Tisch, not Material
DE_SMALL = frozenset('an auf aus bei bis das der die durch für im in mit nach ohne um und von vor zu zum zur'.split())


def lower(text, lang):
    """Lower case; Turkish has two letters: İ is the capital of i, and I that of ı."""
    if lang == 'tr':
        text = text.replace('İ', 'i').replace('I', 'ı')
    return text.lower()


def german(token, term, alone):
    low = token.lower()
    if low in DE_SMALL or DE_ADJECTIVE.fullmatch(low):
        return low
    if DE_INFINITIVE.fullmatch(low):
        if term in DE_VERB_TERMS:
            return low
        if alone and term.endswith('ing'):  # roughing: das Schruppen
            return low[0].upper() + low[1:]
    return token[0] + low[1:] if token.isupper() and len(token) > 1 else token


def expected(word, lang, term):
    """WORD with the capitals that the rules allow. An English term that the shops keep has its own spelling."""
    if word == term:
        return word
    alone = TOKEN.fullmatch(word) is not None

    def one(match):
        token = match.group()
        if token in KEEP:
            return token
        return german(token, term, alone) if lang == 'de' else lower(token, lang)
    return TOKEN.sub(one, word)


def files(gdir):
    """(path, lines, index of the header line, header) of each file with words."""
    for name in sorted(os.listdir(gdir)):
        if name.endswith('.tsv'):
            path = os.path.join(gdir, name)
            with open(path, encoding='utf-8', newline='') as fh:
                lines = fh.read().split('\n')
            at = next((i for i, line in enumerate(lines) if line and not line.startswith('#')), None)
            head = lines[at].split('\t') if at is not None else []
            if 'language' in head and set(CELLS) & set(head):
                yield path, lines, at, head


def wrong(gdir, write=False):
    """[(file, term, word, the word as it should be)]; with WRITE the files get the second one, and nothing else."""
    found = []
    for path, lines, at, head in files(gdir):
        before = len(found)
        for i in range(at + 1, len(lines)):
            cells = lines[i].split('\t')
            if lines[i].startswith('#') or len(cells) != len(head):
                continue  # test_tsv_input.py and termbase.py refuse a row with another number of cells
            row = dict(zip(head, cells))
            for column in set(CELLS) & set(head):
                want = expected(row[column], row['language'], row['term'])
                if want != row[column]:
                    found.append((os.path.basename(path), row['term'], row[column], want))
                    cells[head.index(column)] = want
            lines[i] = '\t'.join(cells)
        if write and len(found) > before:
            with open(path, 'w', encoding='utf-8', newline='') as fh:
                fh.write('\n'.join(lines))
    return found


def twins(gdir):
    """[(language, term, words)] where two words of one term differ only by capitals: they have to be one word."""
    out = []
    for lang in tb.languages(gdir):
        forms = {}
        for r in tb.language_rows(gdir, lang):
            forms.setdefault((r['term'], lower(r['native_term'], lang)), set()).add(r['native_term'])
        out += [(lang, term, sorted(words)) for (term, _), words in forms.items() if len(words) > 1]
    return out


def compare(gdir, ref):
    """(words with other capitals, [what else differs]) between a commit and the files now."""
    changed, other = 0, []
    for path, lines, _, head in files(gdir):
        name = os.path.basename(path)
        old = subprocess.run(['git', '-C', gdir, 'show', '%s:./%s' % (ref, name)], capture_output=True, check=False)
        before = old.stdout.decode('utf-8').split('\n')
        if old.returncode or len(before) != len(lines):
            other.append('%s: a new file, or another number of lines' % name)
            continue
        for number, (a, b) in enumerate(zip(before, lines), 1):
            if a == b:
                continue
            x, y = a.split('\t'), b.split('\t')
            lang = y[head.index('language')] if len(y) == len(head) else ''
            for column, p, q in zip(head, x, y):
                if p != q and column in CELLS and lower(p, lang) == lower(q, lang):
                    changed += 1
                elif p != q:
                    other.append('%s:%d: %s: %s -> %s' % (name, number, column, p, q))
            if len(x) != len(y) or a.startswith('#'):
                other.append('%s:%d: not a row of words' % (name, number))
    return changed, other


def main(argv):
    sys.stdout.reconfigure(encoding='utf-8')
    if argv in (['check'], ['fix']):
        found = wrong(tb.GLOSSARY, write=argv == ['fix'])
        for name, term, word, want in found:
            print('%s: %s: %s -> %s' % (name, term, word, want))
        print('%d words %s' % (len(found), 'changed' if argv == ['fix'] else 'with a capital that no rule allows, or without one'))
        return 1 if found and argv == ['check'] else 0
    if len(argv) == 2 and argv[0] == 'compare':
        changed, other = compare(tb.GLOSSARY, argv[1])
        print('\n'.join(other + ['%d words differ by their capitals only; %d other differences' % (changed, len(other))]))
        return 1 if other else 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
