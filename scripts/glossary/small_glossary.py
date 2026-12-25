# Provenance: a small fixed glossary for the tests of the readers' suggestions, so that a new row in data/glossary breaks none of them; our own code (CamCraftLabs#1256).
"""The words are for the tests only; the file names and the columns are those of data/glossary."""
import atexit
import tempfile
from pathlib import Path

TERM = 'rank term meaning'
WORD = 'rank term meaning language native_term source confidence note'
REVIEW = 'rank term meaning language shown_term verdict reviewer_term status note'  # the first reviews have no source and no day
TERMS = {'tool': ('1', 'what cuts'), 'chuck': ('20', 'holds round stock'), 'stock': ('30', 'what the part is cut from'),
         'major diameter': ('301', 'largest diameter of a thread'), 'mold': ('399', 'hollow tool that gives a part its shape')}


def words(lang, **native):
    return WORD, [(term, lang, word, 'BOOK p. 1', 'high', '') for term, word in native.items()]


FILES = {
    'terms.tsv': (TERM, [('tool',), ('chuck',), ('stock',)]),
    'terms-more.tsv': (TERM, [('major diameter',)]),
    'terms-products.tsv': (TERM, [('mold',)]),
    'rejected-senses.tsv': ('rank term sense_wanted language rejected_word source actual_sense',
                            [('stock', 'sv', 'lager', 'BOOK p. 2', 'goods in a store')]),
    'sv-books.tsv': words('sv', chuck='backchuck', stock='ämne'),
    'sv-products-agent.tsv': (WORD, [('mold', 'sv', 'form', 'agent', 'agent', '')]),
    'de-books.tsv': words('de', chuck='Spannfutter'),
    'fa-books.tsv': words('fa', stock='قطعه'),
    'ja-books.tsv': words('ja', stock='素材'),
    'nl-books.tsv': words('nl', chuck='klauwplaat', stock='materiaal'),
    'nl-review.tsv': (REVIEW, [('tool', 'nl', 'snijgereedschap', 'replace', 'gereedschap', 'reviewer-term', ''),
                               ('major diameter', 'nl', 'buitendiameter', 'correct', '', 'confirmed', '')]),
    'ro-books.tsv': words('ro', chuck='mandrină', stock='semifabricat'),
    'ro-review.tsv': (REVIEW, [('tool', 'ro', 'sculă', 'correct', '', 'confirmed', '')]),
}


def write(folder):
    """Put it into FOLDER, a new folder; its path as a text."""
    Path(folder).mkdir()
    for name, (columns, rows) in FILES.items():
        lines = ['# provenance: made by small_glossary.py', '\t'.join(columns.split())]
        lines += ['\t'.join([TERMS[row[0]][0], row[0], TERMS[row[0]][1], *row[1:]]) for row in rows]
        Path(folder, name).write_text('\n'.join(lines) + '\n', encoding='utf-8')
    Path(folder, 'questions').mkdir()  # data/glossary has a folder too
    return str(folder)


def shared():
    """One copy for the tests that only read it; it goes away at the end of the run."""
    tmp = tempfile.TemporaryDirectory()
    atexit.register(tmp.cleanup)
    return write(Path(tmp.name, 'g'))
