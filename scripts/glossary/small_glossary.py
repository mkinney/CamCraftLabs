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
    return WORD, [(term, TERMS[term][1], lang, word, 'BOOK p. 1', 'high', '') for term, word in native.items()]


FILES = {
    'terms.tsv': (TERM, [('tool', 'what cuts'), ('chuck', 'holds round stock'), ('stock', 'what the part is cut from')]),
    'terms-more.tsv': (TERM, [('major diameter', 'largest diameter of a thread')]),
    'terms-products.tsv': (TERM, [('mold', 'hollow tool that gives a part its shape')]),
    'rejected-senses.tsv': ('rank term sense_wanted language rejected_word source actual_sense',
                            [('stock', 'what the part is cut from', 'sv', 'lager', 'BOOK p. 2', 'goods in a store'),
                             # a word that the glossary shows for the term too (nl-books.tsv)
                             ('stock', 'what the part is cut from', 'nl', 'materiaal', 'BOOK p. 3', 'what a thing is made of')]),
    # a record of the web pass in the format of #1244: suggestions.py reads every *rejected*.tsv file
    'sv-web-rejected.tsv': ('rank term language rejected_word source actual_sense',
                            [('tool', 'sv', 'redskap', 'SV-TEST p. 1', 'a word for another trade')]),
    # a record whose word has a note in brackets: the reader may write the bracket or leave it out
    'ms-web-rejected.tsv': ('rank term language rejected_word source actual_sense',
                            [('chuck', 'ms', 'kerah (collet)', 'MS-TEST p. 1', 'the collet, not the chuck')]),
    'sv-books.tsv': words('sv', chuck='backchuck', stock='ämne'),
    'sv-products-agent.tsv': (WORD, [('mold', 'hollow tool that gives a part its shape', 'sv', 'form', 'agent', 'agent', '')]),
    'de-books.tsv': words('de', chuck='Spannfutter'),
    # the da and no books the end-to-end test of the audit after the merge of #1325 needs
    'da-books.tsv': words('da', chuck='spændepatron'),
    'no-books.tsv': words('no', chuck='spennschuck'),
    # a word with a bracket of its own, as several languages write them (CamCraftLabs#1247)
    'hr-books.tsv': words('hr', chuck='vratilo (spona)'),
    'fa-books.tsv': words('fa', stock='قطعه'),
    'ja-books.tsv': words('ja', stock='素材'),
    'ms-books.tsv': words('ms', chuck='klem'),
    'nl-books.tsv': words('nl', chuck='klauwplaat', stock='materiaal'),
    'nl-review.tsv': (REVIEW, [('tool', 'what cuts', 'nl', 'snijgereedschap', 'replace', 'gereedschap', 'reviewer-term', ''),
                               ('major diameter', 'largest diameter of a thread', 'nl', 'buitendiameter', 'correct', '',
                                'confirmed', '')]),
    'ro-books.tsv': words('ro', chuck='mandrină', stock='semifabricat'),
    'ro-review.tsv': (REVIEW, [('tool', 'what cuts', 'ro', 'sculă', 'correct', '', 'confirmed', '')]),
}


def write(folder):
    """Put it into FOLDER, a new folder; its path as a text. Each row is the term and its cells after the rank."""
    Path(folder).mkdir()
    for name, (columns, rows) in FILES.items():
        lines = ['# provenance: made by small_glossary.py', '\t'.join(columns.split())]
        lines += ['\t'.join([TERMS[row[0]][0], *row]) for row in rows]
        Path(folder, name).write_text('\n'.join(lines) + '\n', encoding='utf-8')
    Path(folder, 'questions').mkdir()  # data/glossary has a folder too
    return str(folder)


def shared():
    """One copy for the tests that only read it; it goes away at the end of the run."""
    tmp = tempfile.TemporaryDirectory()
    atexit.register(tmp.cleanup)
    return write(Path(tmp.name, 'g'))
